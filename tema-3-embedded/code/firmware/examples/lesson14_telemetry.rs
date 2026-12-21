//! Урок 14. Міні-проєкт: телеметрійний модуль. Nucleo-F446RE + MPU-6050 + BMP280 + GPS NEO-M8N.
//! Датчики -> фільтр (ковзне середнє) -> пакет (CSV або бінарний з CRC8) -> USART1 -> CP2102 -> ПК.
//!
//! Схема:
//! * MPU-6050, BMP280: VCC -> 3V3, GND -> GND, SDA -> D14 (PB9), SCL -> D15 (PB8)
//! * GPS NEO-M8N (UART4, 9600): GPS TX -> A1 (PA1), GPS RX -> A0 (PA0), VCC -> 3V3, GND -> GND
//! * CP2102 (USART1, 115200): CP2102 RXD <- D8 (PA9, TX Nucleo), CP2102 TXD -> D2 (PA10), GND -> GND
//! * Службовий лог раз на секунду - defmt через ST-LINK.
//!
//! Протокол - крейт `telemetry` (../lesson14/protocol): спершу виконай там TODO і `cargo test`, потім ший плату.
//! Запуск: cargo run --release --example lesson14_telemetry
#![no_std]
#![no_main]

use core::cell::Cell;

use critical_section::Mutex;
use defmt::{info, warn};
use drivers::{bmp280, math, mpu6050, nmea};
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::i2c::{self, I2c};
use embassy_stm32::mode::Blocking;
use embassy_stm32::time::Hertz;
use embassy_stm32::usart::{self, BufferedUart, BufferedUartRx, Uart};
use embassy_stm32::wdg::IndependentWatchdog;
use embassy_stm32::{bind_interrupts, pac, peripherals};
use embassy_time::{Delay, Duration, Instant, Ticker, Timer};
use embedded_io_async::Read;
use firmware::board;
use static_cell::StaticCell;
use telemetry::{FLAG_BARO_OK, FLAG_GPS_FIX, FLAG_IMU_OK, Frame, MovingAverage};
use {defmt_rtt as _, panic_probe as _};

// ---------- Налаштування ----------
const USE_BINARY: bool = false; // false - текст CSV (видно в будь-якому терміналі), true - бінарний пакет
const TELEMETRY_BAUD: u32 = 115_200;
const GPS_BAUD: u32 = 9600;
const TICK: Duration = Duration::from_millis(10); // IMU - кожен тік, 100 Гц
const BARO_EVERY: u32 = 5; // 50 мс, 20 Гц
const TELEMETRY_EVERY: u32 = 10; // 100 мс, 10 Гц
const STATUS_EVERY: u32 = 100; // 1 с
const REINIT_EVERY: u32 = 200; // 2 с

bind_interrupts!(struct Irqs {
    UART4 => usart::BufferedInterruptHandler<peripherals::UART4>;
});

// Останній фікс GPS: пише задача gps, читає головний цикл (як в уроці 10).
static FIX: Mutex<Cell<Option<nmea::GpsFix>>> = Mutex::new(Cell::new(None));

/// Байти GPS складає в буфер переривання UART4, тож довгі операції в головному циклі їх не гублять.
#[embassy_executor::task]
async fn gps(mut rx: BufferedUartRx<'static>) {
    let mut line = nmea::LineAssembler::default();
    let mut fix = nmea::GpsFix::default();
    let mut buf = [0u8; 64];
    loop {
        let Ok(n) = rx.read(&mut buf).await else { continue };
        for &b in &buf[..n] {
            if let Some(l) = line.feed(b)
                && nmea::parse(l, &mut fix)
            {
                critical_section::with(|cs| FIX.borrow(cs).set(Some(fix)));
            }
        }
    }
}

/// Округлення до цілого. `as` з f32 насичує: 400.00° -> 32767, NaN -> 0, тож переповнення не буде.
fn round_i16(v: f32) -> i16 {
    (if v >= 0.0 { v + 0.5 } else { v - 0.5 }) as i16
}

fn round_i32(v: f32) -> i32 {
    (if v >= 0.0 { v + 0.5 } else { v - 0.5 }) as i32
}

struct Module {
    imu_ok: bool,
    baro_ok: bool,
    p0_pa: Option<f32>, // тиск у точці старту - "нуль" висоти
    roll_deg: f32,
    pitch_deg: f32,
    alt_m: f32,
    roll_avg: MovingAverage<8>,
    pitch_avg: MovingAverage<8>,
    alt_avg: MovingAverage<4>,
    bmp: Option<bmp280::Bmp280>,
    seq: u16,
}

type Bus<'d> = I2c<'d, Blocking, i2c::Master>;

impl Module {
    fn init_sensors(&mut self, bus: &mut Bus<'_>) {
        if !self.imu_ok {
            self.imu_ok = mpu6050::init(bus, &mut Delay).is_ok();
            self.roll_avg.reset();
            self.pitch_avg.reset();
        }
        if !self.baro_ok {
            self.bmp = bmp280::Bmp280::new(bus, bmp280::ADDR_LOW).ok();
            self.baro_ok = self.bmp.is_some();
            self.alt_avg.reset();
        }
    }

    fn read_imu(&mut self, bus: &mut Bus<'_>) {
        let Ok(r) = mpu6050::read(bus) else {
            self.imu_ok = false;
            return;
        };
        let g = |v: i16| f32::from(v) / mpu6050::ACCEL_LSB_PER_G;
        let (ax, ay, az) = (g(r.ax), g(r.ay), g(r.az));
        let g2 = ax * ax + ay * ay + az * az;
        if !(0.01..16.0).contains(&g2) {
            self.imu_ok = false; // нулі або сміття з шини - датчик відвалився (|g| поза 0.1..4)
            return;
        }
        let (roll, pitch) = math::accel_angles(ax, ay, az);
        self.roll_deg = self.roll_avg.add(roll);
        self.pitch_deg = self.pitch_avg.add(pitch);
    }

    fn read_baro(&mut self, bus: &mut Bus<'_>) {
        let p = self
            .bmp
            .as_ref()
            .and_then(|b| b.read(bus).ok())
            .map(|m| m.pressure_pa());
        let Some(p) = p.filter(|p| (30_000.0..110_000.0).contains(p)) else {
            self.baro_ok = false;
            return;
        };
        // "Нуль" висоти - ПЕРШЕ вдале вимірювання; після відновлення датчика опору не змінюємо,
        // інакше висота "стрибне" в 0
        let p0 = *self.p0_pa.get_or_insert(p);
        self.alt_m = self.alt_avg.add(math::altitude_m(p, p0));
    }

    fn build_frame(&mut self, fix: &nmea::GpsFix) -> Frame {
        let f = Frame {
            seq: self.seq,
            time_ms: Instant::now().as_millis() as u32,
            roll_cdeg: if self.imu_ok {
                round_i16(self.roll_deg * 100.0)
            } else {
                0
            },
            pitch_cdeg: if self.imu_ok {
                round_i16(self.pitch_deg * 100.0)
            } else {
                0
            },
            alt_cm: if self.baro_ok { round_i32(self.alt_m * 100.0) } else { 0 },
            lat_e7: if fix.rmc_valid { fix.lat_e7 } else { 0 },
            lon_e7: if fix.rmc_valid { fix.lon_e7 } else { 0 },
            sats: fix.sats,
            flags: (if self.imu_ok { FLAG_IMU_OK } else { 0 })
                | (if self.baro_ok { FLAG_BARO_OK } else { 0 })
                | (if fix.rmc_valid { FLAG_GPS_FIX } else { 0 }),
        };
        self.seq = self.seq.wrapping_add(1); // після 65535 - знову 0
        f
    }
}

fn send(tx: &mut Uart<'_, Blocking>, f: &Frame) {
    // Блокуюче відправлення: 55 байтів на 115200 бод - ~4.8 мс; GPS тим часом приймає переривання
    let _ = if USE_BINARY {
        tx.blocking_write(&telemetry::pack_frame(f))
    } else {
        match telemetry::format_csv::<96>(f) {
            Some(line) => tx.blocking_write(line.as_bytes()),
            None => Ok(()), // не вмістилося (або TODO 4 ще не зроблено) - нічого не шлемо
        }
    };
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let mut p = board::init();
    let mut led = Output::new(p.PA5, Level::Low, Speed::Low);

    if pac::RCC.csr().read().wdgrstf() {
        warn!("УВАГА: перезапуск через watchdog");
    }
    pac::RCC.csr().modify(|w| w.set_rmvf(true));

    let mut tel_cfg = usart::Config::default();
    tel_cfg.baudrate = TELEMETRY_BAUD;
    let mut tx = Uart::new_blocking(p.USART1, p.PA10, p.PA9, tel_cfg).expect("USART1 115200 8N1");

    static TX_BUF: StaticCell<[u8; 16]> = StaticCell::new();
    static RX_BUF: StaticCell<[u8; 512]> = StaticCell::new(); // ~0.5 с даних GPS на 9600 бод
    let mut gps_cfg = usart::Config::default();
    gps_cfg.baudrate = GPS_BAUD;
    let gps_uart = BufferedUart::new(
        p.UART4,
        p.PA1,
        p.PA0,
        TX_BUF.init([0; 16]),
        RX_BUF.init([0; 512]),
        Irqs,
        gps_cfg,
    )
    .expect("UART4 9600 8N1");
    let (_gps_tx, gps_rx) = gps_uart.split();
    spawner.spawn(gps(gps_rx).expect("задача gps"));

    let mut i2c_cfg = i2c::Config::default();
    i2c_cfg.frequency = Hertz::khz(400); // 14 байтів IMU за ~0.4 мс; на довгих дротах - 100 кГц
    i2c_cfg.timeout = Duration::from_millis(10);
    let mut bus = I2c::new_blocking(p.I2C1.reborrow(), p.PB8.reborrow(), p.PB9.reborrow(), i2c_cfg);

    let mut m = Module {
        imu_ok: false,
        baro_ok: false,
        p0_pa: None,
        roll_deg: 0.0,
        pitch_deg: 0.0,
        alt_m: 0.0,
        roll_avg: MovingAverage::new(),
        pitch_avg: MovingAverage::new(),
        alt_avg: MovingAverage::new(),
        bmp: None,
        seq: 0,
    };
    Timer::after_millis(100).await; // датчикам - час прокинутися після подачі живлення
    m.init_sensors(&mut bus);
    info!(
        "Телеметрія: {=str}, IMU {=str}, BARO {=str}",
        if USE_BINARY {
            "бінарний пакет"
        } else {
            "текст CSV"
        },
        if m.imu_ok { "OK" } else { "немає" },
        if m.baro_ok { "OK" } else { "немає" }
    );

    pac::DBGMCU.apb1fzr().modify(|w| w.set_iwdg(true));
    let mut wdg = IndependentWatchdog::new(p.IWDG, 2_000_000); // ~2 с
    wdg.unleash();

    let mut ticker = Ticker::every(TICK);
    let mut n: u32 = 0;
    loop {
        ticker.next().await;
        n = n.wrapping_add(1);
        let fix = critical_section::with(|cs| FIX.borrow(cs).get()).unwrap_or_default();

        if m.imu_ok {
            m.read_imu(&mut bus);
        }
        if m.baro_ok && n.is_multiple_of(BARO_EVERY) {
            m.read_baro(&mut bus);
        }
        if n.is_multiple_of(TELEMETRY_EVERY) {
            send(&mut tx, &m.build_frame(&fix));
        }
        if n.is_multiple_of(STATUS_EVERY) {
            info!(
                "IMU:{=str} BARO:{=str} GPS: sats={} fix={=str} | roll={} pitch={} alt_cm={}",
                if m.imu_ok { "OK" } else { "--" },
                if m.baro_ok { "OK" } else { "--" },
                fix.sats,
                if fix.rmc_valid { "yes" } else { "no" },
                round_i16(m.roll_deg * 100.0),
                round_i16(m.pitch_deg * 100.0),
                round_i32(m.alt_m * 100.0)
            );
            // LD2: горить постійно - є GPS-фікс; блимає - фіксу немає
            if fix.rmc_valid {
                led.set_high();
            } else {
                led.toggle();
            }
        }
        if (!m.imu_ok || !m.baro_ok) && n.is_multiple_of(REINIT_EVERY) {
            // Перезапуск блоку I2C (урок 13) і спроба "оживити" датчик, що відвалився
            drop(bus);
            bus = I2c::new_blocking(p.I2C1.reborrow(), p.PB8.reborrow(), p.PB9.reborrow(), i2c_cfg);
            m.init_sensors(&mut bus);
        }
        wdg.pet();
    }
}

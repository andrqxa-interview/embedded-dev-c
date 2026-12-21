//! Урок 10. Чотири датчики дрона на власних драйверах (крейт `drivers`, трейти embedded-hal):
//! кути з акселерометра MPU-6050, висота з тиску BMP280, курс з магнітометра QMC5883L, GPS NEO-M8N.
//! I2C1 (D14 = SDA, D15 = SCL, живлення 3V3): MPU-6050 (0x68), BMP280 (0x76), QMC5883L (0x0D).
//! GPS на USART1: GPS TX -> D2 (PA10), GPS RX -> D8 (PA9), 9600 бод.
//! Якщо якогось датчика немає - програма працює далі і пише "немає".
//!
//! Запуск: cargo run --release --example lesson10_sensors
#![no_std]
#![no_main]

use core::cell::Cell;

use critical_section::Mutex;
use defmt::info;
use drivers::{bmp280, math, mpu6050, nmea, qmc5883l};
use embassy_executor::Spawner;
use embassy_stm32::i2c::{self, I2c};
use embassy_stm32::usart::{self, BufferedUart, BufferedUartRx};
use embassy_stm32::{bind_interrupts, peripherals};
use embassy_time::{Delay, Duration, Ticker, Timer};
use embedded_io_async::Read;
use firmware::board;
use static_cell::StaticCell;
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    USART1 => usart::BufferedInterruptHandler<peripherals::USART1>;
});

const MAG_DECLINATION_DEG: f32 = 8.0; // магнітне схилення для центру України ~ +8° (схід)

// Останній фікс GPS: пише задача gps, читає main. GpsFix - Copy, тож Cell у критичній секції (урок 7)
static FIX: Mutex<Cell<Option<nmea::GpsFix>>> = Mutex::new(Cell::new(None));

/// Розбирає все, що GPS накидав у кільцевий буфер BufferedUart (його наповнює переривання USART1).
#[embassy_executor::task]
async fn gps(mut rx: BufferedUartRx<'static>) {
    let mut line = nmea::LineAssembler::default();
    let mut fix = nmea::GpsFix::default();
    let (mut ok, mut bad) = (0u32, 0u32);
    let mut buf = [0u8; 64];
    loop {
        let Ok(n) = rx.read(&mut buf).await else { continue }; // задача спить, доки немає байтів
        for &b in &buf[..n] {
            if let Some(l) = line.feed(b) {
                if nmea::parse(l, &mut fix) {
                    ok += 1;
                    critical_section::with(|cs| FIX.borrow(cs).set(Some(fix)));
                } else if !nmea::checksum_ok(l) {
                    bad += 1;
                    info!("NMEA ok {}, погана сума {}", ok, bad);
                }
            }
        }
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = board::init();
    let mut i2c = I2c::new_blocking(p.I2C1, p.PB8, p.PB9, i2c::Config::default()); // 100 кГц

    static TX_BUF: StaticCell<[u8; 64]> = StaticCell::new();
    static RX_BUF: StaticCell<[u8; 512]> = StaticCell::new(); // при 9600 бод це ~0.5 с даних GPS
    let mut gps_config = usart::Config::default();
    gps_config.baudrate = 9600;
    let uart = BufferedUart::new(
        p.USART1,
        p.PA10,
        p.PA9,
        TX_BUF.init([0; 64]),
        RX_BUF.init([0; 512]),
        Irqs,
        gps_config,
    )
    .expect("USART1 9600 8N1");
    let (_tx, rx) = uart.split();
    spawner.spawn(gps(rx).expect("задача gps"));

    Timer::after_millis(500).await;
    info!("Урок 10: датчики");
    let has_mpu = match mpu6050::init(&mut i2c, &mut Delay) {
        Ok(()) => true,
        Err(drivers::Error::WrongChip(id)) => {
            info!("MPU-6050: WHO_AM_I = {=u8:#04x}, очікували 0x68", id);
            false
        }
        Err(drivers::Error::I2c(_)) => false,
    };
    info!("MPU-6050: {}", if has_mpu { "є" } else { "немає" });

    let bmp = bmp280::Bmp280::new(&mut i2c, bmp280::ADDR_LOW).ok();
    let mut p0 = 101_325.0f32;
    if let Some(bmp) = &bmp {
        Timer::after_millis(100).await; // перші вимірювання після старту
        let mut sum = 0.0;
        for _ in 0..10 {
            // середнє з 10 - тиск у точці старту ("нуль" висоти)
            sum += bmp.read(&mut i2c).map_or(p0, |m| m.pressure_pa());
            Timer::after_millis(50).await;
        }
        p0 = sum / 10.0;
    }
    info!("BMP280: {}", if bmp.is_some() { "є" } else { "немає" });

    let has_mag = qmc5883l::init(&mut i2c).is_ok();
    info!("QMC5883L: {}", if has_mag { "є" } else { "немає" });

    // П'ять разів на секунду опитуємо датчики і друкуємо
    let mut ticker = Ticker::every(Duration::from_millis(200));
    loop {
        ticker.next().await;
        if has_mpu {
            match mpu6050::read(&mut i2c) {
                Ok(r) => {
                    let g = |v: i16| f32::from(v) / mpu6050::ACCEL_LSB_PER_G;
                    let (roll, pitch) = math::accel_angles(g(r.ax), g(r.ay), g(r.az));
                    let gz = f32::from(r.gz) / mpu6050::GYRO_LSB_PER_DPS;
                    info!("IMU крен {=f32} тангаж {=f32} gz {=f32} °/с", roll, pitch, gz);
                }
                Err(_) => info!("IMU помилка I2C"),
            }
        }
        if let Some(Ok(m)) = bmp.as_ref().map(|b| b.read(&mut i2c)) {
            let pa = m.pressure_pa();
            let t = m.temp_centi as f32 / 100.0;
            info!("BARO {=f32} °C {=f32} Па h={=f32} м", t, pa, math::altitude_m(pa, p0));
        }
        if has_mag && let Ok(m) = qmc5883l::read(&mut i2c) {
            let heading = math::heading_deg(f32::from(m.x), f32::from(m.y), MAG_DECLINATION_DEG);
            info!("MAG курс {=f32}°", heading);
        }
        let fix = critical_section::with(|cs| FIX.borrow(cs).get());
        if let Some(fix) = fix.filter(|f| f.rmc_valid) {
            info!(
                "GPS {=u8:02}:{=u8:02}:{=u8:02} {} {} супутн. {} h={} см",
                fix.hour, fix.minute, fix.second, fix.lat_e7, fix.lon_e7, fix.sats, fix.alt_cm
            );
        } else {
            info!("GPS немає фіксу");
        }
    }
}

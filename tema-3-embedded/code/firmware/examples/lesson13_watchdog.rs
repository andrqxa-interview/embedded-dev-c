//! Урок 13. Надійність: незалежний сторожовий таймер (IWDG), причина скидання, стани датчика, логування.
//! Схема: BMP280 на I2C1 (VCC -> 3V3, GND -> GND, SDA -> D14, SCL -> D15).
//! Під час роботи висмикни дріт SDA - побачиш DEGRADED -> FAILED, встав назад - OK.
//! Символ 'h' у терміналі консолі (USART2) імітує зависання - через ~4 с IWDG перезапустить плату.
//! Мітку часу в кожному рядку логу дає embassy-time (feature `defmt-timestamp-uptime` у Cargo.toml).
//!
//! Запуск: cargo run --release --example lesson13_watchdog
#![no_std]
#![no_main]

use defmt::{debug, error, info, warn};
use drivers::bmp280::{self, Bmp280};
use embassy_executor::Spawner;
use embassy_stm32::i2c::{self, I2c};
use embassy_stm32::mode::Blocking;
use embassy_stm32::pac;
use embassy_stm32::wdg::IndependentWatchdog;
use embassy_time::{Duration, Instant, Ticker};
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

const FAILS_TO_FAILED: u32 = 5; // 5 поганих читань поспіль -> FAILED
const REINIT_PERIOD: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, PartialEq, defmt::Format)]
enum SensorState {
    Ok,
    Degraded,
    Failed,
}

/// Причина останнього скидання з RCC_CSR. Порядок важливий: при скиданні від watchdog теж стоїть PADRSTF.
fn reset_cause() -> &'static str {
    let csr = pac::RCC.csr().read();
    if csr.wdgrstf() {
        "IWDG (незалежний watchdog - зависання!)"
    } else if csr.wwdgrstf() {
        "WWDG (віконний watchdog)"
    } else if csr.sftrstf() {
        "програмне скидання (SCB::sys_reset)"
    } else if csr.lpwrrstf() {
        "низьке живлення"
    } else if csr.borrstf() || csr.porrstf() {
        "увімкнення живлення / просідання напруги (POR/BOR)"
    } else if csr.padrstf() {
        "кнопка RESET (пін NRST) або перепрошивка"
    } else {
        "невідома"
    }
}

fn pressure_plausible(pa: u32) -> bool {
    pa > 30_000 && pa < 110_000 // від ~9 км над морем до сильного антициклону
}

struct BaroMonitor {
    dev: Option<Bmp280>,
    state: SensorState,
    consecutive_fails: u32,
    last_good_pa: u32,
    last_reinit: Instant,
}

impl BaroMonitor {
    fn set_state(&mut self, s: SensorState) {
        if s == self.state {
            return;
        }
        match s {
            SensorState::Ok => info!("BMP280: {} -> {}", self.state, s),
            SensorState::Degraded => warn!("BMP280: {} -> {}", self.state, s),
            SensorState::Failed => error!("BMP280: {} -> {}", self.state, s),
        }
        self.state = s;
    }

    fn try_init(&mut self, bus: &mut I2c<'_, Blocking, i2c::Master>) {
        self.last_reinit = Instant::now();
        match Bmp280::new(bus, bmp280::ADDR_LOW) {
            Ok(dev) => {
                self.dev = Some(dev);
                self.consecutive_fails = 0;
                self.set_state(SensorState::Ok);
            }
            Err(_) => debug!("BMP280: ініціалізація не вдалася"),
        }
    }

    fn read(&mut self, bus: &mut I2c<'_, Blocking, i2c::Master>) {
        let pa = self
            .dev
            .as_ref()
            .and_then(|d| d.read(bus).ok())
            .map(|m| m.press_q24_8 / 256)
            .filter(|&pa| pressure_plausible(pa));
        match pa {
            Some(pa) => {
                self.last_good_pa = pa;
                self.consecutive_fails = 0;
                self.set_state(SensorState::Ok);
            }
            None => {
                self.consecutive_fails += 1;
                let s = if self.consecutive_fails >= FAILS_TO_FAILED {
                    SensorState::Failed
                } else {
                    SensorState::Degraded
                };
                self.set_state(s);
            }
        }
    }
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let mut p = board::init();
    let mut console = board::console(p.USART2, p.PA2, p.PA3);

    let by_watchdog = pac::RCC.csr().read().wdgrstf();
    let cause = reset_cause();
    pac::RCC.csr().modify(|w| w.set_rmvf(true)); // інакше прапорці "доживуть" до наступного старту
    if by_watchdog {
        error!("Старт. Причина скидання: {=str}", cause);
    } else {
        info!("Старт. Причина скидання: {=str}", cause);
    }

    pac::DBGMCU.apb1fzr().modify(|w| w.set_iwdg(true)); // під налагоджувачем на паузі IWDG теж стоїть
    // LSI ~32 кГц неточний (17-47 кГц за даташитом), тож реальний час - приблизно 3-6 с.
    let mut wdg = IndependentWatchdog::new(p.IWDG, 4_000_000); // тайм-аут у мікросекундах
    wdg.unleash(); // з цієї миті IWDG рахує, і зупинити його можна лише скиданням

    let mut cfg = i2c::Config::default();
    cfg.timeout = Duration::from_millis(10); // зависла шина не повинна зупинити цикл назавжди
    let mut bus = I2c::new_blocking(p.I2C1.reborrow(), p.PB8.reborrow(), p.PB9.reborrow(), cfg);

    let mut baro = BaroMonitor {
        dev: None,
        state: SensorState::Failed,
        consecutive_fails: 0,
        last_good_pa: 0,
        last_reinit: Instant::now(),
    };
    baro.try_init(&mut bus);
    if baro.state != SensorState::Ok {
        error!("BMP280 не знайдено, працюємо без нього і пробуємо ще");
    }

    let mut ticker = Ticker::every(Duration::from_millis(100));
    let mut n: u32 = 0;
    loop {
        if baro.state == SensorState::Failed {
            if baro.last_reinit.elapsed() >= REINIT_PERIOD {
                // Перезапуск блоку I2C: drop вимикає периферію, new_blocking вмикає її зі скиданням.
                drop(bus);
                bus = I2c::new_blocking(p.I2C1.reborrow(), p.PB8.reborrow(), p.PB9.reborrow(), cfg);
                baro.try_init(&mut bus);
            }
        } else {
            baro.read(&mut bus);
        }

        n += 1;
        if n.is_multiple_of(10) {
            if baro.state == SensorState::Ok {
                info!(
                    "тиск {} Па, стан {}, збоїв поспіль {}",
                    baro.last_good_pa, baro.state, baro.consecutive_fails
                );
            } else {
                warn!(
                    "тиск {} Па, стан {}, збоїв поспіль {}",
                    baro.last_good_pa, baro.state, baro.consecutive_fails
                );
            }
        }

        if board::try_read(&mut console) == Some(b'h') {
            warn!("Імітуємо зависання: нескінченний цикл без wdg.pet()");
            #[allow(clippy::empty_loop)]
            loop {} // watchdog не "годують" - через ~4 с апаратний перезапуск
        }

        wdg.pet(); // "я жива": поки цикл крутиться, IWDG не спрацює
        ticker.next().await;
    }
}

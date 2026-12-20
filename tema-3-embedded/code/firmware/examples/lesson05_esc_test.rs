//! Урок 5. Тест безколекторного мотора через ESC - ТІЛЬКИ НА ГРУПОВОМУ СТЕНДІ З ВИКЛАДАЧЕМ.
//! ПЕРЕД УВІМКНЕННЯМ: пропелер ЗНЯТО, мотор прикручений до стенда, LiPo у вогнетривкому мішку,
//! поруч вогнегасник/пісок, ніхто не тримає руки біля мотора.
//!
//! Запуск: cargo run --release --example lesson05_esc_test
//! Схема: сигнальний дріт ESC (білий/жовтий) -> D6 (PB10 = TIM2_CH3); чорний/коричневий -> GND Nucleo.
//! ЧЕРВОНИЙ дріт BEC (5 В) з ESC до Nucleo НЕ підключай, якщо Nucleo живиться від USB.
//!
//! Команди в терміналі USART2 (tio /dev/ttyACM0, 115200):
//! * `a` - "арм": дозволити мотор (тільки якщо газ на мінімумі);
//! * `+` і `-` - газ +/- 25 мкс (не більше THROTTLE_LIMIT_US);
//! * `0` або пробіл, або кнопка B1 - НЕГАЙНА зупинка (1000 мкс) і дізарм.
#![no_std]
#![no_main]

use defmt::info;
use embassy_stm32::gpio::{Input, OutputType, Pull};
use embassy_stm32::time::hz;
use embassy_stm32::timer::low_level::CountingMode;
use embassy_stm32::timer::simple_pwm::{PwmPin, SimplePwm};
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

const THROTTLE_MIN_US: u32 = 1000; // мотор стоїть
const THROTTLE_LIMIT_US: u32 = 1300; // навчальна межа: ~30 % газу, більше на столі не треба
const STEP_US: u32 = 25;
const PERIOD_US: u32 = 20_000; // 50 Гц - як у сервоприводу

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = board::init();
    let mut console = board::console(p.USART2, p.PA2, p.PA3);
    let stop_button = Input::new(p.PC13, Pull::None); // B1 - аварійна зупинка

    let esc_pin = PwmPin::new(p.PB10, OutputType::PushPull); // PB10 = D6
    let mut pwm = SimplePwm::new(
        p.TIM2,
        None,
        None,
        Some(esc_pin),
        None,
        hz(50),
        CountingMode::EdgeAlignedUp,
    );
    let mut esc = pwm.ch3();
    esc.set_duty_cycle_fraction(THROTTLE_MIN_US, PERIOD_US); // ESC має бачити мінімум одразу
    esc.enable();

    let mut throttle_us = THROTTLE_MIN_US;
    let mut armed = false;
    let mut apply = |throttle_us: &mut u32, armed: bool| {
        if !armed {
            *throttle_us = THROTTLE_MIN_US; // без арму - завжди мінімум
        }
        *throttle_us = (*throttle_us).clamp(THROTTLE_MIN_US, THROTTLE_LIMIT_US);
        esc.set_duty_cycle_fraction(*throttle_us, PERIOD_US);
        info!(
            "{}  газ, мкс: {}",
            if armed { "ARMED" } else { "DISARMED" },
            *throttle_us
        );
    };

    info!("ESC тест. Пропелер знято? Мотор закріплено? 'a' - арм, '0' - стоп.");
    loop {
        // Кнопка B1 - аварійна зупинка, перевіряємо на кожному проході
        if stop_button.is_low() && armed {
            armed = false;
            apply(&mut throttle_us, armed);
        }
        let Some(c) = board::try_read(&mut console) else {
            continue;
        };
        match c {
            b'0' | b' ' => armed = false,
            b'a' => armed = throttle_us == THROTTLE_MIN_US,
            b'+' if armed => throttle_us += STEP_US,
            b'-' if armed => throttle_us = throttle_us.saturating_sub(STEP_US),
            _ => continue, // інші символи (Enter тощо) ігноруємо
        }
        apply(&mut throttle_us, armed);
    }
}

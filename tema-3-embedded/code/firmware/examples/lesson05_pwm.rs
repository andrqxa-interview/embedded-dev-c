//! Урок 5. ШІМ: плавна яскравість LD2 (TIM2_CH1, PA5) і сервопривід SG90 (TIM3_CH2, D9 = PC7).
//! Схема SG90: коричневий -> GND, червоний -> 5 В від ОКРЕМОГО джерела (або 5V Nucleo без навантаження),
//!             помаранчевий (сигнал) -> D9 (PC7). GND сервоприводу і Nucleo - спільний!
//! Команди в терміналі USART2 (tio /dev/ttyACM0): число 0..180 + Enter - кут сервоприводу.
//! Запуск: cargo run --release --example lesson05_pwm
//!
//! Тактування таймерів: APB1 = 42 МГц, але подільник APB1 != 1, тому таймери APB1 отримують x2 = 84 МГц.
#![no_std]
#![no_main]

use defmt::info;
use embassy_stm32::gpio::OutputType;
use embassy_stm32::pac;
use embassy_stm32::peripherals::TIM3;
use embassy_stm32::time::hz;
use embassy_stm32::timer::low_level::CountingMode;
use embassy_stm32::timer::simple_pwm::{PwmPin, SimplePwm};
use embassy_time::{Duration, Instant};
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

const SERVO_MIN_US: u32 = 1000; // імпульс для 0 градусів
const SERVO_MAX_US: u32 = 2000; // імпульс для 180 градусів
const SERVO_PERIOD_US: u32 = 20_000; // 50 Гц
const LED_STEPS: u32 = 1000; // 1000 кроків яскравості

/// Кут 0..180 -> ширина імпульсу в мікросекундах (лінійно).
fn angle_to_us(angle: u32) -> u32 {
    SERVO_MIN_US + (SERVO_MAX_US - SERVO_MIN_US) * angle.min(180) / 180
}

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = board::init();
    let mut console = board::console(p.USART2, p.PA2, p.PA3);

    // PA5 -> TIM2_CH1: LD2 тепер керує таймер, а не Output. 1 кГц.
    let led_pin = PwmPin::new(p.PA5, OutputType::PushPull);
    let mut led_pwm = SimplePwm::new(
        p.TIM2,
        Some(led_pin),
        None,
        None,
        None,
        hz(1000),
        CountingMode::EdgeAlignedUp,
    );
    let mut led = led_pwm.ch1();
    led.enable();

    // PC7 (D9) -> TIM3_CH2: сигнал сервоприводу, 50 Гц
    let servo_pin = PwmPin::new(p.PC7, OutputType::PushPull);
    let mut servo_pwm = SimplePwm::new(
        p.TIM3,
        None,
        Some(servo_pin),
        None,
        None,
        hz(50),
        CountingMode::EdgeAlignedUp,
    );
    let mut servo = servo_pwm.ch2();
    servo.enable();

    // embassy сам порахував PSC і ARR під 50 Гц - подивимось, які саме
    let (psc, arr) = (pac::TIM3.psc().read(), pac::TIM3.arr().read().arr());
    let timer_hz = embassy_stm32::rcc::frequency::<TIM3>().0;
    info!(
        "Урок 5: таймер {} Гц, TIM3: PSC = {}, ARR = {}; введи кут 0..180 і натисни Enter",
        timer_hz, psc, arr
    );

    let mut set_angle = |angle: u32| {
        let us = angle_to_us(angle);
        // частка періоду: us / 20000; новий CCR діє з наступного періоду
        servo.set_duty_cycle_fraction(us, SERVO_PERIOD_US);
        info!("Кут: {} -> імпульс, мкс: {}", angle.min(180), us);
    };
    set_angle(90); // середнє положення

    let mut brightness: u32 = 0; // 0..LED_STEPS
    let mut rising = true;
    let mut last_fade = Instant::now();
    let mut number: Option<u32> = None; // цифри, набрані до Enter
    loop {
        // 1) Плавна зміна яскравості LD2 кожні 10 мс, без блокуючих затримок
        if last_fade.elapsed() >= Duration::from_millis(10) {
            last_fade = Instant::now();
            brightness = if rising { brightness + 10 } else { brightness - 10 };
            if brightness == 0 || brightness == LED_STEPS {
                rising = !rising; // дійшли до краю - розвертаємось
            }
            led.set_duty_cycle_fraction(brightness, LED_STEPS);
        }
        // 2) Читаємо число посимвольно до Enter
        while let Some(c) = board::try_read(&mut console) {
            match c {
                b'\r' | b'\n' => {
                    if let Some(angle) = number.take() {
                        set_angle(angle);
                    }
                }
                b'0'..=b'9' => {
                    let n = number.unwrap_or(0) * 10 + u32::from(c - b'0');
                    number = Some(n.min(999)); // 250 -> обмежимо до 180 у set_angle
                }
                _ => {}
            }
        }
    }
}

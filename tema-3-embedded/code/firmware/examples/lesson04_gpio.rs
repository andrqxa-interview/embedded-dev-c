//! Урок 4. GPIO: зовнішній світлодіод, кнопка з підтяжкою, усунення дребезгу.
//! Схема: D7 (PA8) -> резистор 330 Ом -> LED -> GND;  кнопка між D4 (PB5) і GND.
//! Синя кнопка B1 (PC13) на платі вмикає/вимикає LD2 (PA5).
//! Запуск: cargo run --release --example lesson04_gpio
#![no_std]
#![no_main]

use defmt::info;
use embassy_stm32::gpio::{Input, Level, Output, Pull, Speed};
use embassy_time::{Duration, Instant};
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

const DEBOUNCE: Duration = Duration::from_millis(30);

/// Усунення дребезгу: новий стан приймаємо, лише якщо він тримається DEBOUNCE.
struct Debouncer<'d> {
    pin: Input<'d>,
    stable: Level,        // "чистий" стан після фільтра
    last_raw: Level,      // останнє сире читання
    last_change: Instant, // коли сире читання змінилося востаннє
}

impl<'d> Debouncer<'d> {
    fn new(pin: Input<'d>) -> Self {
        // ненатиснута кнопка = HIGH
        Self {
            pin,
            stable: Level::High,
            last_raw: Level::High,
            last_change: Instant::now(),
        }
    }

    /// true рівно один раз на кожне натискання (перехід HIGH -> LOW).
    fn pressed(&mut self, now: Instant) -> bool {
        let raw = self.pin.get_level();
        if raw != self.last_raw {
            self.last_raw = raw;
            self.last_change = now; // контакт ще "скаче" - перезапускаємо відлік
        }
        if now - self.last_change >= DEBOUNCE && raw != self.stable {
            self.stable = raw; // стабільно достатньо довго - приймаємо
            return self.stable == Level::Low;
        }
        false
    }
}

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = board::init();

    // Виходи: LD2 (PA5) і зовнішній LED (PA8); Level::Low - рівень ще до перемикання в режим виходу
    let mut led = Output::new(p.PA5, Level::Low, Speed::Low);
    let mut ext_led = Output::new(p.PA8, Level::Low, Speed::Low);
    // Зовнішня кнопка: внутрішня підтяжка до 3.3 В. B1: резистор підтяжки вже стоїть на платі.
    let mut ext_button = Debouncer::new(Input::new(p.PB5, Pull::Up));
    let mut user_button = Debouncer::new(Input::new(p.PC13, Pull::None));

    let mut presses: u32 = 0;
    info!("Урок 4: натискай кнопки");
    loop {
        let now = Instant::now();
        if ext_button.pressed(now) {
            ext_led.toggle();
            presses += 1;
            let state = if ext_led.is_set_high() { "ON" } else { "OFF" };
            info!("Зовнішня кнопка, натискань: {}, LED: {}", presses, state);
        }
        if user_button.pressed(now) {
            led.toggle();
            info!("Кнопка B1, LD2: {}", if led.is_set_high() { "ON" } else { "OFF" });
        }
    }
}

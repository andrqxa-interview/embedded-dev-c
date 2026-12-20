//! Урок 3. Перша прошивка: блимання LD2 і повідомлення через defmt.
//! Запуск: cargo run --release --example lesson03_blinky
#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::{Instant, Timer};
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = board::init(); // тактування 84 МГц, таймер для embassy-time
    let mut led = Output::new(p.PA5, Level::Low, Speed::Low); // LD2 = PA5

    info!("Привіт! Nucleo-F446RE на зв'язку. SYSCLK = {} Гц", board::SYSCLK_HZ);

    let mut counter: u32 = 0;
    loop {
        // "вічний" цикл: прошивка ніколи не завершується
        led.set_high(); // увімкнути LED
        Timer::after_millis(500).await;
        led.set_low(); // вимкнути LED
        Timer::after_millis(500).await;
        counter += 1;
        info!("Блимання #{}, час роботи, с: {}", counter, Instant::now().as_secs());
    }
}

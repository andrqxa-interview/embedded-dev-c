//! Урок 9. UART-міст: усе, що приходить з GPS (USART1, 9600), пересилаємо в консоль (USART2, 115200),
//! а те, що набираєш у консолі, - у USART1. Так видно "сирі" NMEA-рядки GPS.
//! Схема GPS NEO-M8N: VCC -> 3V3 (або 5V, якщо модуль має стабілізатор - дивись маркування),
//! GND -> GND, TX модуля -> D2 (PA10 = USART1_RX), RX модуля -> D8 (PA9 = USART1_TX).
//! TX одного пристрою - завжди на RX іншого!
//!
//! Запуск: cargo run --release --example lesson09_uart_bridge
//! NMEA-рядки читай у другому терміналі: tio /dev/ttyACM0
#![no_std]
#![no_main]

use defmt::info;
use embassy_stm32::usart::{self, Uart};
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = board::init();
    let mut console = board::console(p.USART2, p.PA2, p.PA3);
    let mut config = usart::Config::default();
    config.baudrate = 9600; // NEO-M8N за замовчуванням: 9600 бод, 8N1
    let mut gps = Uart::new_blocking(p.USART1, p.PA10, p.PA9, config).expect("USART1 9600 8N1");

    info!("UART-міст: GPS (USART1 9600) <-> консоль (USART2 115200)");
    loop {
        // Опитування без очікування. На 9600 бод байт приходить раз на ~1 мс - цикл встигає.
        // Для надійного прийому на високих швидкостях - DMA і async (див. урок).
        if let Some(b) = board::try_read(&mut gps) {
            console.blocking_write(&[b]).ok();
        }
        if let Some(b) = board::try_read(&mut console) {
            gps.blocking_write(&[b]).ok();
        }
    }
}

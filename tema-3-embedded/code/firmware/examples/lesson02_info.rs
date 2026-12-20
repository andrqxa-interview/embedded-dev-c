//! Урок 2. "Паспорт" мікроконтролера: частота, обсяг Flash, ідентифікатор і унікальний номер чипа.
//! Запуск: cargo run --release --example lesson02_info (логи defmt друкує probe-rs).
#![no_std]
#![no_main]

use defmt::info;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::pac;
use embassy_time::Instant;
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

/// Заводський запис обсягу Flash у КБ (довідник STM32F446, розділ "Device electronic signature").
const FLASHSIZE_BASE: *const u16 = 0x1FFF_7A22 as *const u16;

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = board::init();
    let mut led = Output::new(p.PA5, Level::Low, Speed::Low); // LD2

    info!("=== Nucleo-F446RE ===");
    info!("Частота ядра, МГц: {}", board::SYSCLK_HZ / 1_000_000);
    // SAFETY: адреса з довідника, 16-бітне значення, записане на заводі; лише читаємо
    let flash_kb = unsafe { core::ptr::read_volatile(FLASHSIZE_BASE) };
    info!("Flash, КБ: {}", flash_kb);
    info!("DEV_ID: {:#05x}", pac::DBGMCU.idcode().read().dev_id()); // 0x421 = STM32F446
    info!("UID: {}", embassy_stm32::uid::uid_hex());

    let mut last_report = Instant::now();
    let mut loops: u32 = 0;
    loop {
        loops += 1;
        // рахуємо, скільки разів за секунду обертається головний цикл
        if last_report.elapsed().as_millis() >= 1000 {
            last_report = Instant::now();
            info!("Проходів циклу за секунду: {}", loops);
            loops = 0;
            led.toggle();
        }
    }
}

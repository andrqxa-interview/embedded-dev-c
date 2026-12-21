//! Урок 9. SPI: читаємо регістр ідентифікатора BMP280 (0xD0), очікуємо 0x58.
//! Потрібен 6-контактний модуль BMP280 (VCC GND SCL SDA CSB SDO). Схема (SPI1):
//!
//! * VCC -> 3V3, GND -> GND
//! * SCL (SCK)  -> D13 (PA5). УВАГА: це ж пін LD2 - світлодіод блиматиме під час обміну, це нормально;
//!   LD2 як звичайний вихід у цій програмі використати НЕ можна (компілятор не дасть: p.PA5 уже зайнятий).
//! * SDA (MOSI) -> D11 (PA7)
//! * SDO (MISO) -> D12 (PA6)
//! * CSB (CS)   -> D10 (PB6), звичайний GPIO-вихід, керуємо вручну
//!
//! Після того як CSB хоч раз опустили в LOW, BMP280 лишається в режимі SPI до вимкнення живлення.
//!
//! Запуск: cargo run --release --example lesson09_spi_bmp280_id
#![no_std]
#![no_main]

use defmt::info;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::spi::{self, Spi};
use embassy_stm32::time::Hertz;
use embassy_time::Timer;
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

const REG_CHIP_ID: u8 = 0xD0;

#[embassy_executor::main]
async fn main(_spawner: embassy_executor::Spawner) {
    let p = board::init();
    let mut config = spi::Config::default(); // режим 0 (CPOL = 0, CPHA = 0), старший біт першим
    config.frequency = Hertz::khz(700); // 84 МГц / 700 кГц = 120 -> подільник 128 -> 656 кГц
    // PA5 = SCK, PA7 = MOSI, PA6 = MISO - AF5; компілятор перевіряє, що піни справді від SPI1
    let mut spi = Spi::new_blocking(p.SPI1, p.PA5, p.PA7, p.PA6, config);
    let mut cs = Output::new(p.PB6, Level::High, Speed::High); // у спокої HIGH - пристрій не вибраний

    Timer::after_millis(100).await;
    loop {
        let mut buf = [REG_CHIP_ID | 0x80, 0x00]; // біт 7 = 1 - "читання" у BMP280
        cs.set_low(); // вибрати пристрій
        // SPI - повний дуплекс: поки шлемо 2 байти, одночасно отримуємо 2 байти (на місці відправлених)
        let result = spi.blocking_transfer_in_place(&mut buf);
        cs.set_high(); // звільнити шину
        result.expect("SPI");
        let id = buf[1]; // buf[0] прийшов, поки ми ще передавали адресу, - сміття
        info!(
            "BMP280 chip id = {=u8:#04x} {}",
            id,
            if id == 0x58 {
                "(OK)"
            } else {
                "(очікували 0x58)"
            }
        );
        Timer::after_secs(1).await;
    }
}

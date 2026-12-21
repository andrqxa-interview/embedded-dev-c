//! Урок 9. I2C-сканер: шукає всі пристрої на шині I2C1 (D14 = PB9 = SDA, D15 = PB8 = SCL).
//! Підключи один або кілька модулів: VCC -> 3V3, GND -> GND, SDA -> D14, SCL -> D15.
//!
//! Запуск: cargo run --release --example lesson09_i2c_scan
#![no_std]
#![no_main]

use defmt::info;
use embassy_stm32::i2c::{self, I2c};
use embassy_stm32::time::Hertz;
use embassy_time::{Duration, Timer};
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

fn device_name(addr: u8) -> &'static str {
    match addr {
        0x0D => "QMC5883L (магнітометр)",
        0x1E => "HMC5883L (магнітометр)",
        0x3C => "SSD1306 (дисплей)",
        0x3D => "SSD1306 (дисплей, адреса 2)",
        0x42 => "u-blox GPS (DDC/I2C)",
        0x68 => "MPU-6050 (IMU)",
        0x69 => "MPU-6050 (IMU, AD0=1)",
        0x76 => "BMP280 (барометр, SDO=GND)",
        0x77 => "BMP280 (барометр, SDO=VCC)",
        _ => "невідомий",
    }
}

#[embassy_executor::main]
async fn main(_spawner: embassy_executor::Spawner) {
    let p = board::init();
    let mut config = i2c::Config::default();
    config.frequency = Hertz::khz(100); // стандартна швидкість, найнадійніша на макетці
    config.scl_pullup = true; // слабка внутрішня підтяжка; на модулях зазвичай є свої 4.7-10 кОм
    config.sda_pullup = true;
    config.timeout = Duration::from_millis(5);
    // Піни - відкритий стік, альтернативна функція AF4: embassy налаштує сам
    let mut i2c = I2c::new_blocking(p.I2C1, p.PB8, p.PB9, config);

    Timer::after_millis(500).await;
    info!("Урок 9: I2C-сканер");
    loop {
        info!("Сканую I2C...");
        let mut found = 0;
        for addr in 1..127u8 {
            // 7-бітна адреса як є: embassy сам зсуне її і додасть біт R/W
            let mut byte = [0u8; 1];
            if i2c.blocking_read(addr, &mut byte).is_ok() {
                info!("  {=u8:#04x}  {}", addr, device_name(addr));
                found += 1;
            }
        }
        info!("Знайдено пристроїв: {}", found);
        if found == 0 {
            info!("Перевір живлення 3V3, GND, SDA/SCL (не переплутані?)");
        }
        Timer::after_secs(5).await;
    }
}

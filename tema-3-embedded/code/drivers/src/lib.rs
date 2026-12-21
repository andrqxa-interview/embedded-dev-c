//! Драйвери датчиків курсу (уроки 10, 13, 14). Залежать лише від трейтів `embedded-hal`, а не від
//! embassy чи конкретного чипа: та сама бібліотека працює на STM32, ESP32, RP2040 - і на ПК у тестах.
//!
//! Тести: `cargo test` у цій папці (на ПК, без плати).
#![cfg_attr(not(test), no_std)]
#![allow(clippy::unusual_byte_groupings)] // біти в літералах групуємо за полями регістрів, як у даташиті

pub mod bmp280;
pub mod math;
pub mod mpu6050;
pub mod nmea;
pub mod qmc5883l;

#[cfg(test)]
mod fake_i2c;

/// Помилка драйвера: або помилка шини I2C, або на адресі виявився не той чип.
#[derive(Debug, PartialEq)]
pub enum Error<E> {
    I2c(E),
    /// Регістр ідентифікатора повернув інше значення (наприклад, BME280 замість BMP280).
    WrongChip(u8),
}

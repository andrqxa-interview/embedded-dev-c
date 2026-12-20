//! Урок 9. Логіка "прошивки", що не залежить від заліза: її і тестуємо на ПК.
//! Модулі - ті самі, що в темах 2-3: кільцевий буфер, CRC-8, розбір NMEA, сторож батареї.
pub mod battery_guard;
pub mod crc8;
pub mod hal;
pub mod nmea;
pub mod ring_buffer;

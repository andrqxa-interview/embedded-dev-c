// Урок 10. Робота з бітами та типи фіксованого розміру.
// Збірка: rustc --edition 2024 example.rs && ./example

use std::mem::{offset_of, size_of};

// Прапорці статусу дрона: кожен займає свій біт
const FLAG_ARMED: u8 = 1 << 0; // 0000 0001 - мотори активовані (arm)
const FLAG_GPS_OK: u8 = 1 << 1; // 0000 0010 - є GPS-фікс
const FLAG_BATT_LOW: u8 = 1 << 2; // 0000 0100 - низький заряд
const FLAG_FAILSAFE: u8 = 1 << 3; // 0000 1000 - аварійний режим

// Байт у вигляді "0000 0000": дві тетради по 4 біти
fn bin(v: u8) -> String {
    format!("{:04b} {:04b}", v >> 4, v & 0x0F)
}

fn print_status(label: &str, status: u8) {
    let mut names = String::from("[");
    for (flag, name) in [
        (FLAG_ARMED, "ARMED"),
        (FLAG_GPS_OK, "GPS_OK"),
        (FLAG_BATT_LOW, "BATT_LOW"),
        (FLAG_FAILSAFE, "FAILSAFE"),
    ] {
        if status & flag != 0 {
            names.push(' ');
            names.push_str(name);
        }
    }
    names.push_str(" ]");
    println!("{}  {names:<28}{label}", bin(status));
}

// Записати 16-бітне число двома байтами, little-endian (молодший байт першим)
fn write_u16_le(buf: &mut [u8], value: u16) {
    buf[0] = (value & 0xFF) as u8;
    buf[1] = (value >> 8) as u8;
}

fn read_u16_le(buf: &[u8]) -> u16 {
    buf[0] as u16 | (buf[1] as u16) << 8
}

fn xor_checksum(data: &[u8]) -> u8 {
    data.iter().fold(0, |sum, &b| sum ^ b)
}

// CRC-8, поліном 0x07 (x^8 + x^2 + x + 1), початкове значення 0
fn crc8(data: &[u8]) -> u8 {
    let mut crc: u8 = 0x00;
    for &byte in data {
        crc ^= byte;
        for _ in 0..8 {
            if crc & 0x80 != 0 {
                crc = (crc << 1) ^ 0x07;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

// Звичайна структура: Rust сам обирає порядок полів
#[allow(dead_code)] // поля потрібні лише для size_of / offset_of
struct RustPacket {
    start: u8,
    alt_dm: u16,
    battery: u8,
}

// repr(C): поля строго в написаному порядку, як у C - з «дірками» вирівнювання
#[repr(C)]
#[allow(dead_code)]
struct CPacket {
    start: u8,
    alt_dm: u16,
    battery: u8,
}

fn main() {
    println!("=== Системи числення ===");
    let v: u8 = 0b1011_0010;
    println!("двійкова {} = десяткова {v} = шістнадцяткова 0x{v:02X}", bin(v));
    println!(
        "0xFF = {}, 0x10 = {}, 0x80 = {}, {{:08b}} для 5 = {:08b}",
        0xFF, 0x10, 0x80, 5
    );

    println!("\n=== Типи фіксованого розміру ===");
    println!("u8: {} байт, {}..{}", size_of::<u8>(), u8::MIN, u8::MAX);
    println!("u16: {} байти, {}..{}", size_of::<u16>(), u16::MIN, u16::MAX);
    println!("i16: {} байти, {}..{}", size_of::<i16>(), i16::MIN, i16::MAX);
    let full: u8 = 255;
    println!(
        "255u8.wrapping_add(1) = {}, checked_add(1) = {:?}",
        full.wrapping_add(1),
        full.checked_add(1)
    );
    let letter: u8 = 65;
    println!(
        "u8 65 як число: {letter}, як символ (as char): {}",
        letter as char
    );

    println!("\n=== Бітові операції (a = 1100 1010, b = 1010 0110) ===");
    let a: u8 = 0xCA;
    let b: u8 = 0xA6;
    println!("a & b  = {}", bin(a & b));
    println!("a | b  = {}", bin(a | b));
    println!("a ^ b  = {}", bin(a ^ b));
    println!("!a     = {}", bin(!a));
    println!("a << 2 = {}", bin(a << 2));
    println!("a >> 3 = {}", bin(a >> 3));
    println!("!a як число: {} (u8 лишається u8, розширення до int немає)", !a);

    println!("\n=== Прапорці статусу ===");
    let mut status: u8 = 0;
    print_status("старт", status);
    status |= FLAG_GPS_OK; // встановити біт
    print_status("GPS зловив", status);
    status |= FLAG_ARMED;
    print_status("мотори активовано", status);
    status |= FLAG_BATT_LOW;
    print_status("заряд низький", status);
    status &= !FLAG_GPS_OK; // скинути біт
    print_status("GPS втрачено", status);
    status ^= FLAG_FAILSAFE; // перемкнути біт
    print_status("увімкнено failsafe", status);
    let can_fly = status & FLAG_ARMED != 0 && status & FLAG_GPS_OK != 0;
    println!("Можна летіти по точках? {}", if can_fly { "так" } else { "ні" });

    println!("\n=== Поле з кількох бітів: режим польоту у старших 4 бітах ===");
    let reg: u8 = 0b0101_0011; // режим 5, прапорці 0011
    println!(
        "регістр {}: режим = {}, прапорці = {}",
        bin(reg),
        (reg >> 4) & 0x0F,
        bin(reg & 0x0F)
    );

    println!("\n=== Пакування в байти (little-endian) ===");
    let alt: u16 = 1234;
    let mut packet = [0u8; 2];
    write_u16_le(&mut packet, alt);
    println!(
        "1234 = 0x{alt:04X} -> байти: 0x{:02X} 0x{:02X}",
        packet[0], packet[1]
    );
    println!("прочитали назад: {}", read_u16_le(&packet));
    println!(
        "стандартна бібліотека: to_le_bytes = {:02X?}, from_le_bytes = {}",
        alt.to_le_bytes(),
        u16::from_le_bytes(packet)
    );

    println!("\n=== Контрольні суми ===");
    let mut data = [0x01u8, 0x02, 0x03, 0xF0];
    println!("XOR {{01 02 03 F0}} = 0x{:02X}", xor_checksum(&data));
    println!("CRC8(\"123456789\") = 0x{:02X} (еталон 0xF4)", crc8(b"123456789"));
    data[1] = 0x03; // "пошкодили" один біт
    println!(
        "один біт змінився: XOR = 0x{:02X}, CRC8 = 0x{:02X}",
        xor_checksum(&data),
        crc8(&data)
    );

    println!("\n=== Розкладка структур у пам'яті ===");
    println!(
        "RustPacket: даних 4 байти, size_of = {}, offset_of(alt_dm) = {}, offset_of(battery) = {}",
        size_of::<RustPacket>(),
        offset_of!(RustPacket, alt_dm),
        offset_of!(RustPacket, battery)
    );
    println!(
        "CPacket (repr(C)): size_of = {}, offset_of(alt_dm) = {}, offset_of(battery) = {}",
        size_of::<CPacket>(),
        offset_of!(CPacket, alt_dm),
        offset_of!(CPacket, battery)
    );
}

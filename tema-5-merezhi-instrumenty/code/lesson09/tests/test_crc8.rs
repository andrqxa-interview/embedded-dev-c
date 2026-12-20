#![allow(unused)] // константи й імпорти знадобляться, коли заміниш todo!()
//! Урок 9. Тести CRC-8. Вправа 1: заміни todo!() справжніми перевірками.
use lesson09::crc8::crc8;

const FRAME: [u8; 25] = [
    24, 0x02, 0x01, 0x40, 0xE2, 0x01, 0x00, 0x6A, 0xFF, 0xE6, 0x00, 0xD2, 0x04, 0x00, 0x00, 0x08,
    0x13, 0x12, 0x1E, 0x50, 0x80, 0x31, 0x12, 0x0C, 0x07,
];

// Готовий: еталонне значення ("check value") з опису алгоритму CRC-8/SMBUS.
#[test]
fn check_value_123456789() {
    assert_eq!(crc8(b"123456789"), 0xF4);
}

// Вправа 1а (★). Порожні дані -> 0x00.
#[test]
fn empty_data_gives_zero() {
    todo!("crc8(&[]) must be 0x00");
}

// Вправа 1б (★). Один байт 0x01 -> 0x07 (сам поліном).
#[test]
fn single_byte() {
    todo!("crc8(&[0x01]) must be 0x07");
}

// Вправа 1в (★★). CRC ловить перешкоду: зміни в пакеті FRAME БУДЬ-ЯКИЙ один біт (перебери всі
// біти всіх байтів у циклі) - CRC має щоразу відрізнятися від початкової.
#[test]
fn detects_any_single_bit_flip() {
    todo!("flip every bit of FRAME and check assert_ne!");
}

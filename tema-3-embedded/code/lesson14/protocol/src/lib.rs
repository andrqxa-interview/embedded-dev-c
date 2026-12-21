//! Протокол телеметрії уроку 14 - один крейт і для прошивки (no_std), і для приймача на ПК.
//! Виконай TODO 1-4 і перевір на ПК: `cargo test` (поки TODO не зроблено, тести падають).
//!
//! Бінарний пакет (28 байтів):
//! `[0] 0xAA  [1] 0x55  [2] LEN = 24  [3..27] корисні дані  [27] CRC8 від байтів [2..27] (LEN + дані)`.
//! Корисні дані (little-endian - молодший байт першим, як у пам'яті STM32 і x86):
//!
//! | зсув | тип | поле |
//! |---|---|---|
//! | 0 | u16 | `seq` - номер пакета (за ним приймач бачить втрати) |
//! | 2 | u32 | `time_ms` - мс від старту |
//! | 6 | i16 | `roll_cdeg` - крен у сотих градуса (-150 = -1.50°) |
//! | 8 | i16 | `pitch_cdeg` - тангаж у сотих градуса |
//! | 10 | i32 | `alt_cm` - висота від точки старту, см |
//! | 14 | i32 | `lat_e7` - широта * 10^7 (50.4501° = 504501000) |
//! | 18 | i32 | `lon_e7` - довгота * 10^7 |
//! | 22 | u8 | `sats` - кількість супутників |
//! | 23 | u8 | `flags` - біти `FLAG_*` |
//!
//! Текстовий рядок: `TEL,seq,time_ms,roll_cdeg,pitch_cdeg,alt_cm,lat_e7,lon_e7,sats,flags*HH\n`,
//! де HH - CRC8 (дві великі hex-цифри) від усіх символів ДО `*` (від `T` включно).
#![cfg_attr(not(test), no_std)]
#![allow(unused)]

pub use heapless::String;

pub const SYNC1: u8 = 0xAA;
pub const SYNC2: u8 = 0x55;
pub const PAYLOAD_LEN: usize = 24;
pub const FRAME_LEN: usize = 2 + 1 + PAYLOAD_LEN + 1; // 28

pub const FLAG_IMU_OK: u8 = 0x01;
pub const FLAG_BARO_OK: u8 = 0x02;
pub const FLAG_GPS_FIX: u8 = 0x04;

/// Один кадр телеметрії: цілі числа у фіксованих одиницях, як у MAVLink.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    pub seq: u16,
    pub time_ms: u32,
    pub roll_cdeg: i16,
    pub pitch_cdeg: i16,
    pub alt_cm: i32,
    pub lat_e7: i32,
    pub lon_e7: i32,
    pub sats: u8,
    pub flags: u8,
}

// TODO 1 (★★): CRC-8, поліном 0x07, початкове значення 0x00 ("CRC-8/SMBUS").
// Для кожного байта: crc ^= байт; потім 8 разів: якщо старший біт crc = 1 - crc = (crc << 1) ^ 0x07,
// інакше crc = crc << 1 (зсув u8 сам відкидає старший біт). Перевірка: crc8(b"123456789") = 0xF4.
pub fn crc8(data: &[u8]) -> u8 {
    // TODO
    0
}

/// Ковзне середнє з N останніх значень (кільцевий буфер, тема 2).
pub struct MovingAverage<const N: usize> {
    buf: [f32; N],
    index: usize,
    count: usize,
    sum: f32,
}

impl<const N: usize> Default for MovingAverage<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> MovingAverage<N> {
    pub const fn new() -> Self {
        Self {
            buf: [0.0; N],
            index: 0,
            count: 0,
            sum: 0.0,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    // TODO 2 (★★): додати значення і повернути середнє з УСІХ наявних (поки їх менше N - з тих, що є).
    // Підтримуй суму: відняти найстаріше, коли буфер повний, і додати нове - без циклу по буферу.
    pub fn add(&mut self, x: f32) -> f32 {
        // TODO
        0.0
    }
}

// TODO 3 (★★): запакувати кадр у 28 байтів за форматом з початку файла.
// Числа - через to_le_bytes() (молодший байт першим); i16/i32 теж мають to_le_bytes().
// НЕ перетворюй struct на байти "як у пам'яті" (transmute, #[repr(C)] + копія): компілятор вставляє
// "дірки" вирівнювання між полями, а порядок байтів на іншій платформі може бути інший.
// Останній байт - crc8 від байтів [2..27] (LEN + дані).
pub fn pack_frame(f: &Frame) -> [u8; FRAME_LEN] {
    // TODO
    [0; FRAME_LEN]
}

// TODO 4 (★★★): текстовий рядок "TEL,...*HH\n" у рядок фіксованої місткості N (без купи).
// 1) write! основної частини (без '*'), 2) crc8 від цієї частини (s.as_bytes()), 3) writeln! "*{:02X}".
// heapless::String реалізує core::fmt::Write: write! повертає Err, якщо не вмістилося - тоді поверни None.
pub fn format_csv<const N: usize>(f: &Frame) -> Option<String<N>> {
    // TODO
    None
}

// ---------- Приймальна сторона (готова, без TODO) ----------

/// Рядок або пакет схожий на телеметрію, але пошкоджений (CRC або формат).
#[derive(Debug, PartialEq)]
pub struct Corrupt;

/// Розбір рядка "TEL,...*HH" (без '\n' і '\r'). None - це не телеметрія (ігнорувати).
pub fn parse_text_line(line: &str) -> Option<Result<Frame, Corrupt>> {
    line.starts_with("TEL,").then(|| parse_checked(line))
}

fn parse_checked(line: &str) -> Result<Frame, Corrupt> {
    let (body, hex) = line.split_once('*').ok_or(Corrupt)?;
    if hex.len() != 2 || u8::from_str_radix(hex, 16) != Ok(crc8(body.as_bytes())) {
        return Err(Corrupt); // після '*' рівно дві hex-цифри CRC
    }
    let fields = &body["TEL,".len()..];
    let mut it = fields.split(',');
    // Кожне поле парситься у свій тип: число поза межами типу - теж пошкоджений рядок.
    let mut next = || it.next().ok_or(Corrupt);
    let f = Frame {
        seq: next()?.parse().map_err(|_| Corrupt)?,
        time_ms: next()?.parse().map_err(|_| Corrupt)?,
        roll_cdeg: next()?.parse().map_err(|_| Corrupt)?,
        pitch_cdeg: next()?.parse().map_err(|_| Corrupt)?,
        alt_cm: next()?.parse().map_err(|_| Corrupt)?,
        lat_e7: next()?.parse().map_err(|_| Corrupt)?,
        lon_e7: next()?.parse().map_err(|_| Corrupt)?,
        sats: next()?.parse().map_err(|_| Corrupt)?,
        flags: next()?.parse().map_err(|_| Corrupt)?,
    };
    if it.next().is_some() {
        return Err(Corrupt); // зайві поля
    }
    Ok(f)
}

/// Розпакувати 24 байти корисних даних (дзеркально до pack_frame).
pub fn unpack_payload(p: &[u8; PAYLOAD_LEN]) -> Frame {
    let u16_at = |i: usize| u16::from_le_bytes([p[i], p[i + 1]]);
    let u32_at = |i: usize| u32::from_le_bytes([p[i], p[i + 1], p[i + 2], p[i + 3]]);
    Frame {
        seq: u16_at(0),
        time_ms: u32_at(2),
        roll_cdeg: u16_at(6) as i16,
        pitch_cdeg: u16_at(8) as i16,
        alt_cm: u32_at(10) as i32,
        lat_e7: u32_at(14) as i32,
        lon_e7: u32_at(18) as i32,
        sats: p[22],
        flags: p[23],
    }
}

/// Автомат розбору бінарних пакетів: годуємо по байту, він сам шукає 0xAA 0x55.
#[derive(Default)]
pub struct BinaryParser {
    state: u8,
    buf: [u8; 1 + PAYLOAD_LEN + 1], // LEN + дані + CRC
    count: usize,
}

impl BinaryParser {
    pub fn new() -> Self {
        Self::default()
    }

    /// Some(Ok) - готовий пакет, Some(Err) - пакет з поганою CRC (відкинуто), None - ще збираємо.
    pub fn feed(&mut self, b: u8) -> Option<Result<Frame, Corrupt>> {
        match self.state {
            0 => self.state = u8::from(b == SYNC1), // чекаємо 0xAA
            1 => self.state = if b == SYNC2 { 2 } else { u8::from(b == SYNC1) },
            2 => {
                if usize::from(b) == PAYLOAD_LEN {
                    self.buf[0] = b;
                    self.count = 1;
                    self.state = 3;
                } else {
                    self.state = u8::from(b == SYNC1);
                }
            }
            _ => {
                self.buf[self.count] = b;
                self.count += 1;
                if self.count < self.buf.len() {
                    return None;
                }
                self.state = 0;
                if crc8(&self.buf[..1 + PAYLOAD_LEN]) != self.buf[1 + PAYLOAD_LEN] {
                    return Some(Err(Corrupt));
                }
                let payload = self.buf[1..1 + PAYLOAD_LEN].try_into().expect("24 байти");
                return Some(Ok(unpack_payload(payload)));
            }
        }
        None
    }
}

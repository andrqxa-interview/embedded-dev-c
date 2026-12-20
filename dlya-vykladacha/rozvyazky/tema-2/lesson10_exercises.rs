// Урок 10. Розв'язки вправ: біти, прапорці, пакування телеметрії, CRC8.
// Збірка: rustc --edition 2024 lesson10_exercises.rs && ./lesson10_exercises

const FLAG_ARMED: u8 = 1 << 0;
const FLAG_GPS_OK: u8 = 1 << 1;
const FLAG_BATT_LOW: u8 = 1 << 2;
const FLAG_FAILSAFE: u8 = 1 << 3;

// Вправа 1 (★). Робота з прапорцями.
// set_flag - повертає status з УВІМКНЕНИМ бітом flag (решта без змін),
// clear_flag - з ВИМКНЕНИМ бітом flag, has_flag - true, якщо біт flag увімкнений.
fn set_flag(status: u8, flag: u8) -> u8 {
    status | flag
}

fn clear_flag(status: u8, flag: u8) -> u8 {
    status & !flag
}

fn has_flag(status: u8, flag: u8) -> bool {
    status & flag != 0
}

// Вправа 2 (★). Байт як 8 символів b'0'/b'1', старший біт зліва.
// to_binary(5) == *b"00000101". Без format! - через зсуви і маску.
fn to_binary(value: u8) -> [u8; 8] {
    let mut out = [b'0'; 8];
    for (i, c) in out.iter_mut().enumerate() {
        if (value >> (7 - i)) & 1 == 1 {
            *c = b'1';
        }
    }
    out
}

// Вправа 3 (★★). 16-бітне число в байти little-endian і назад - вручну, зсувами.
// write_u16_le пише в buf[0] молодший байт (value & 0xFF), у buf[1] - старший (value >> 8).
// read_u16_le збирає число з buf[0] (молодший) і buf[1] (старший). Не забудь `as u16`.
fn write_u16_le(buf: &mut [u8], value: u16) {
    buf[0] = (value & 0xFF) as u8;
    buf[1] = (value >> 8) as u8;
}

fn read_u16_le(buf: &[u8]) -> u16 {
    buf[0] as u16 | (buf[1] as u16) << 8
}

// Вправа 4 (★). Контрольна сума XOR усіх байтів. Для порожнього - 0.
fn xor_checksum(data: &[u8]) -> u8 {
    data.iter().fold(0, |sum, &b| sum ^ b)
}

// Вправа 5 (★★). CRC-8, поліном 0x07, початкове значення 0x00.
// Для кожного байта: crc ^= байт; 8 разів: якщо старший біт crc (0x80) = 1 -
// crc = (crc << 1) ^ 0x07, інакше crc = crc << 1.
// Еталон: CRC8 рядка "123456789" = 0xF4.
fn crc8(data: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &byte in data {
        crc ^= byte;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 {
                (crc << 1) ^ 0x07
            } else {
                crc << 1
            };
        }
    }
    crc
}

// Вправа 6 (★★★). ПІДСУМКОВА: пакет телеметрії.
// Формат пакета - рівно TELEM_LEN = 6 байтів:
//   [0] 0xA5             стартовий байт (маркер початку пакета)
//   [1] alt_dm & 0xFF    висота в дециметрах, молодший байт   } little-endian
//   [2] alt_dm >> 8      висота, старший байт                  }
//   [3] battery          заряд, %
//   [4] flags            прапорці статусу
//   [5] CRC8 байтів [0]..[4]
// pack_telemetry записує пакет в out і повертає його довжину (6);
//   якщо out.len() < 6 - нічого не пише і повертає 0.
// unpack_telemetry перевіряє довжину (рівно 6), стартовий байт, CRC і battery <= 100;
//   якщо щось не так - None. Інакше Some(Telemetry).
// Використай свої write_u16_le, read_u16_le і crc8.
const START_BYTE: u8 = 0xA5;
const TELEM_LEN: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Telemetry {
    alt_dm: u16, // висота, дециметри (1234 = 123.4 м)
    battery: u8, // заряд, %
    flags: u8,   // FLAG_...
}

fn pack_telemetry(t: &Telemetry, out: &mut [u8]) -> usize {
    if out.len() < TELEM_LEN {
        return 0;
    }
    out[0] = START_BYTE;
    write_u16_le(&mut out[1..3], t.alt_dm);
    out[3] = t.battery;
    out[4] = t.flags;
    out[5] = crc8(&out[..5]);
    TELEM_LEN
}

fn unpack_telemetry(packet: &[u8]) -> Option<Telemetry> {
    if packet.len() != TELEM_LEN || packet[0] != START_BYTE || crc8(&packet[..5]) != packet[5] {
        return None;
    }
    let t = Telemetry {
        alt_dm: read_u16_le(&packet[1..3]),
        battery: packet[3],
        flags: packet[4],
    };
    if t.battery > 100 {
        return None;
    }
    Some(t)
}

fn main() {
    let mut failed = 0;
    let mut check = |ok: bool, name: &str| {
        if ok {
            println!("[OK]   {name}");
        } else {
            println!("[FAIL] {name}");
            failed += 1;
        }
    };

    let s = set_flag(set_flag(0, FLAG_ARMED), FLAG_BATT_LOW);
    check(s == 0b0000_0101, "1: ARMED + BATT_LOW = 0000 0101");
    check(
        set_flag(s, FLAG_ARMED) == s,
        "1: повторне встановлення нічого не ламає",
    );
    check(
        clear_flag(s, FLAG_ARMED) == FLAG_BATT_LOW,
        "1: скинули ARMED, BATT_LOW лишився",
    );
    check(
        clear_flag(s, FLAG_GPS_OK) == s,
        "1: скидання вимкненого біта нічого не змінює",
    );
    check(
        has_flag(s, FLAG_BATT_LOW) && !has_flag(s, FLAG_GPS_OK),
        "1: has_flag",
    );
    check(
        has_flag(0xFF, FLAG_FAILSAFE) && !has_flag(0, FLAG_FAILSAFE),
        "1: has_flag на 0xFF і 0",
    );

    check(to_binary(5) == *b"00000101", "2: 5 = 00000101");
    check(to_binary(0xB2) == *b"10110010", "2: 0xB2 = 10110010");
    check(
        to_binary(0) == *b"00000000" && to_binary(255) == *b"11111111",
        "2: 0 і 255",
    );

    let mut buf = [0u8; 4];
    write_u16_le(&mut buf, 0x04D2);
    check(buf[0] == 0xD2 && buf[1] == 0x04, "3: 0x04D2 -> D2 04");
    write_u16_le(&mut buf[2..], 65535);
    check(
        buf[2] == 0xFF && buf[3] == 0xFF && read_u16_le(&buf[2..]) == 65535,
        "3: 65535 туди-назад",
    );
    check(read_u16_le(&buf) == 1234, "3: прочитали 1234");
    check(
        read_u16_le(&[0x00, 0x01]) == 256,
        "3: 00 01 -> 256 (старший байт другий)",
    );
    check(
        read_u16_le(&buf) == u16::from_le_bytes([buf[0], buf[1]]),
        "3: збігається з u16::from_le_bytes",
    );

    check(
        xor_checksum(&[0x01, 0x02, 0x03, 0xF0]) == 0xF0,
        "4: XOR {01 02 03 F0} = F0",
    );
    check(xor_checksum(&[]) == 0, "4: порожній -> 0");
    check(xor_checksum(&[0x5A, 0x5A]) == 0, "4: x ^ x = 0");

    check(crc8(b"123456789") == 0xF4, "5: CRC8(\"123456789\") = 0xF4");
    check(crc8(&[0x00]) == 0x00, "5: CRC8({00}) = 00");
    check(
        crc8(&[0x01]) == 0x07 && crc8(&[0xFF]) == 0xF3,
        "5: CRC8({01}) = 07, CRC8({FF}) = F3",
    );

    let t = Telemetry {
        alt_dm: 1234,
        battery: 87,
        flags: FLAG_ARMED | FLAG_GPS_OK,
    };
    let mut pkt = [0u8; 8];
    let len = pack_telemetry(&t, &mut pkt);
    check(
        len == 6 && pkt[..5] == [0xA5, 0xD2, 0x04, 87, 0x03],
        "6: пакет A5 D2 04 57 03 + CRC",
    );
    check(
        len == 6 && pkt[5] == crc8(&pkt[..5]),
        "6: останній байт - CRC8 перших п'яти",
    );
    let mut tiny = [0u8; 4];
    check(
        pack_telemetry(&t, &mut tiny) == 0 && tiny == [0; 4],
        "6: замалий буфер -> 0, нічого не записано",
    );

    check(unpack_telemetry(&pkt[..len]) == Some(t), "6: розпакували назад");

    let mut broken = [0u8; TELEM_LEN];
    broken.copy_from_slice(&pkt[..TELEM_LEN]);
    broken[3] = 88; // один байт пошкоджено в дорозі
    check(
        unpack_telemetry(&broken).is_none(),
        "6: пошкоджений пакет відкинуто",
    );

    let mut wrong_start = broken;
    wrong_start[3] = 87;
    wrong_start[0] = 0x00;
    wrong_start[5] = crc8(&wrong_start[..5]); // навіть з «правильною» CRC
    check(
        unpack_telemetry(&wrong_start).is_none(),
        "6: неправильний стартовий байт",
    );
    check(
        unpack_telemetry(&pkt[..2]).is_none() && unpack_telemetry(&pkt[..7]).is_none(),
        "6: неправильна довжина",
    );

    let mut bad_batt = [0xA5, 0x00, 0x00, 150, 0x00, 0];
    bad_batt[5] = crc8(&bad_batt[..5]);
    check(
        unpack_telemetry(&bad_batt).is_none(),
        "6: заряд 150% - неможливе значення",
    );

    let max_t = Telemetry {
        alt_dm: 65535,
        battery: 100,
        flags: 0x0F,
    };
    let mut max_pkt = [0u8; TELEM_LEN];
    let max_len = pack_telemetry(&max_t, &mut max_pkt);
    check(
        unpack_telemetry(&max_pkt[..max_len]) == Some(max_t),
        "6: граничні значення туди-назад",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

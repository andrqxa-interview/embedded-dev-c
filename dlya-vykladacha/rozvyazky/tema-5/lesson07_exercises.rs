// Урок 7. Вправи: порядок байтів, пакет телеметрії, облік втрат, UDP-сокет на localhost.
// Linux / WSL / macOS / Windows. Збірка: rustc --edition 2024 exercises.rs && ./exercises
// Розв'язок для викладача.

use std::io;
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::time::Duration;

// Готова: CRC-8, поліном 0x07 (тема 3, урок 14). crc8(b"123456789") == 0xF4.
fn crc8(data: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &b in data {
        crc ^= b;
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

// Вправа 1 (★). Мережевий порядок (big-endian) вручну, зсувами, без to_be_bytes:
// put_u16be повертає 2 байти (старший першим), get_u32be збирає 4 байти з b[pos..].
fn put_u16be(v: u16) -> [u8; 2] {
    [(v >> 8) as u8, (v & 0xFF) as u8]
}

fn get_u32be(b: &[u8], pos: usize) -> u32 {
    u32::from(b[pos]) << 24
        | u32::from(b[pos + 1]) << 16
        | u32::from(b[pos + 2]) << 8
        | u32::from(b[pos + 3])
}

// Вправа 2 (★★). Пакет телеметрії (тема 3, урок 14), 28 байтів:
// [0]=0xAA [1]=0x55 [2]=24, [3..27] дані LITTLE-endian, [27]=crc8 від байтів [2..27].
// Зсуви в даних: 0 seq u16, 2 time_ms u32, 6 roll i16, 8 pitch i16, 10 alt_cm i32,
// 14 lat_e7 i32, 18 lon_e7 i32, 22 sats u8, 23 flags u8.
// Підказка: out[3..5].copy_from_slice(&t.seq.to_le_bytes()).
const FRAME_LEN: usize = 28;

#[derive(Debug, Clone, PartialEq)]
struct Telemetry {
    seq: u16,
    time_ms: u32,
    roll_cdeg: i16,
    pitch_cdeg: i16,
    alt_cm: i32,
    lat_e7: i32,
    lon_e7: i32,
    sats: u8,
    flags: u8,
}

fn pack_telemetry(t: &Telemetry) -> [u8; FRAME_LEN] {
    let mut out = [0u8; FRAME_LEN];
    out[..3].copy_from_slice(&[0xAA, 0x55, 24]);
    out[3..5].copy_from_slice(&t.seq.to_le_bytes());
    out[5..9].copy_from_slice(&t.time_ms.to_le_bytes());
    out[9..11].copy_from_slice(&t.roll_cdeg.to_le_bytes());
    out[11..13].copy_from_slice(&t.pitch_cdeg.to_le_bytes());
    out[13..17].copy_from_slice(&t.alt_cm.to_le_bytes());
    out[17..21].copy_from_slice(&t.lat_e7.to_le_bytes());
    out[21..25].copy_from_slice(&t.lon_e7.to_le_bytes());
    out[25] = t.sats;
    out[26] = t.flags;
    out[27] = crc8(&out[2..27]);
    out
}

// Вправа 3 (★★). Розпакувати: рівно 28 байтів, синхробайти, LEN = 24, правильна CRC. Помилка -> None.
// Підказка: i32::from_le_bytes(d[10..14].try_into().unwrap()) - зріз у масив [u8; 4].
fn unpack_telemetry(frame: &[u8]) -> Option<Telemetry> {
    if frame.len() != FRAME_LEN
        || frame[..3] != [0xAA, 0x55, 24]
        || crc8(&frame[2..27]) != frame[27]
    {
        return None;
    }
    let d = &frame[3..27];
    let u16_at = |i: usize| u16::from_le_bytes([d[i], d[i + 1]]);
    let u32_at = |i: usize| u32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]);
    Some(Telemetry {
        seq: u16_at(0),
        time_ms: u32_at(2),
        roll_cdeg: u16_at(6) as i16,
        pitch_cdeg: u16_at(8) as i16,
        alt_cm: u32_at(10) as i32,
        lat_e7: u32_at(14) as i32,
        lon_e7: u32_at(18) as i32,
        sats: d[22],
        flags: d[23],
    })
}

// Вправа 4 (★★). Облік втрат за номером seq (u16, після 65535 іде 0).
// Перший пакет - точка відліку. Далі: різниця d = seq - очікуваний за модулем 65536
// (seq.wrapping_sub(expected)); d == 0 - норма; 0 < d < 32768 - пропущено d пакетів (lost += d),
// потім норма; d >= 32768 - старий/дубльований пакет (old_or_dup += 1), очікуваний НЕ змінюється.
// received рахує всі пакети.
#[derive(Default)]
struct SeqTracker {
    received: u32,
    lost: u32,
    old_or_dup: u32,
    expected: Option<u16>, // None - ще не було жодного пакета
}

impl SeqTracker {
    fn feed(&mut self, seq: u16) {
        self.received += 1;
        if let Some(exp) = self.expected {
            let d = seq.wrapping_sub(exp);
            if d >= 32768 {
                self.old_or_dup += 1;
                return;
            }
            self.lost += u32::from(d);
        }
        self.expected = Some(seq.wrapping_add(1));
    }
}

// Вправа 5 (★★). "127.0.0.1:14550" -> SocketAddrV4. Порт 1..=65535, тільки цифри. Помилка -> None.
// Підказка: text.rsplit_once(':'), addr.parse::<Ipv4Addr>().
// (text.parse::<SocketAddrV4>() теж є в std, але порт 0 пропускає - перевір!)
fn parse_endpoint(text: &str) -> Option<SocketAddrV4> {
    let (addr, port) = text.rsplit_once(':')?;
    if port.is_empty() || !port.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let port: u16 = port.parse().ok()?;
    if port == 0 {
        return None;
    }
    Some(SocketAddrV4::new(addr.parse::<Ipv4Addr>().ok()?, port))
}

// Вправа 6 (★★★). Справжній UDP на localhost в одній програмі:
// 1) сокет-приймач: UdpSocket::bind("127.0.0.1:0") (порт 0 - ОС сама вибере вільний),
//    rx.local_addr()? - дізнатись, який саме;
// 2) сокет-відправник (теж bind на порт 0), send_to(data, адреса приймача);
// 3) rx.set_read_timeout(Some(1 с)), recv_from у буфер - повернути отримані байти.
// Тайм-аут або помилка - Err (оператор ? передасть її нагору).
// Закривати сокети не треба: Drop закриє їх сам на будь-якому шляху виходу, навіть при помилці.
fn udp_loopback(data: &[u8]) -> io::Result<Vec<u8>> {
    let rx = UdpSocket::bind("127.0.0.1:0")?;
    let tx = UdpSocket::bind("127.0.0.1:0")?;
    tx.send_to(data, rx.local_addr()?)?;
    rx.set_read_timeout(Some(Duration::from_secs(1)))?;
    let mut buf = [0u8; 1500];
    let (n, _from) = rx.recv_from(&mut buf)?;
    Ok(buf[..n].to_vec())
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

    check(
        put_u16be(14550) == [0x38, 0xD6],
        "1: 14550 -> 38 D6 (як у заголовку UDP)",
    );
    check(
        get_u32be(&[0xC0, 0xA8, 0x01, 0x0A], 0) == 0xC0A8010A,
        "1: C0 A8 01 0A -> 192.168.1.10",
    );
    check(
        put_u16be(14550) == 14550u16.to_be_bytes(),
        "1: збігається з to_be_bytes (те саме, що htons у C)",
    );

    let t = Telemetry {
        seq: 258,
        time_ms: 123456,
        roll_cdeg: -150,
        pitch_cdeg: 230,
        alt_cm: 1234,
        lat_e7: 504501000,
        lon_e7: 305234000,
        sats: 12,
        flags: 0x07,
    };
    let f = pack_telemetry(&t);
    check(f[..3] == [0xAA, 0x55, 24], "2: AA 55 18 на початку");
    check(f[3..5] == [0x02, 0x01], "2: seq 258 little-endian: 02 01");
    check(f[9..11] == [0x6A, 0xFF], "2: roll -150 -> 6A FF");
    check(f[0] == 0xAA && f[27] == crc8(&f[2..27]), "2: CRC8 у кінці");

    check(unpack_telemetry(&f).as_ref() == Some(&t), "3: туди й назад");
    let mut broken = f;
    broken[12] ^= 0x10;
    check(
        unpack_telemetry(&broken).is_none(),
        "3: зіпсований біт -> None",
    );
    check(unpack_telemetry(&f[..27]).is_none(), "3: 27 байтів -> None");
    let mut wrong_len = f;
    wrong_len[2] = 25;
    wrong_len[27] = crc8(&wrong_len[2..27]);
    check(
        unpack_telemetry(&wrong_len).is_none(),
        "3: LEN != 24 -> None навіть з правильною CRC",
    );

    let mut s = SeqTracker::default();
    for seq in [10, 11, 12, 15, 16] {
        s.feed(seq);
    }
    check(
        s.received == 5 && s.lost == 2 && s.old_or_dup == 0,
        "4: 10 11 12 15 16 - втрачено 2 (13, 14)",
    );
    s.feed(16);
    s.feed(14);
    check(
        s.received == 7 && s.lost == 2 && s.old_or_dup == 2,
        "4: дубль 16 і запізнілий 14",
    );
    let mut w = SeqTracker::default();
    for seq in [65534, 65535, 0, 2] {
        w.feed(seq);
    }
    check(
        w.received == 4 && w.lost == 1 && w.old_or_dup == 0,
        "4: перехід 65535 -> 0 - не втрата; пропущено тільки 1",
    );

    check(
        parse_endpoint("127.0.0.1:14550") == Some(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 14550)),
        "5: 127.0.0.1:14550",
    );
    check(
        parse_endpoint("127.0.0.1").is_none()
            && parse_endpoint("127.0.0.1:0").is_none()
            && parse_endpoint("127.0.0.1:70000").is_none(),
        "5: без порту, порт 0, порт > 65535 - помилка",
    );
    check(
        parse_endpoint("300.1.1.1:5760").is_none()
            && parse_endpoint(":5760").is_none()
            && parse_endpoint("1.2.3.4:57x").is_none()
            && parse_endpoint("1.2.3.4:+57").is_none(),
        "5: погана адреса або порт з літерами - помилка",
    );

    check(
        udp_loopback(&f).is_ok_and(|rx| rx == f),
        "6: пакет пройшов через UDP на localhost без змін",
    );
    check(
        udp_loopback(&[0x01]).is_ok_and(|rx| rx == [0x01]),
        "6: 1-байтова датаграма",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

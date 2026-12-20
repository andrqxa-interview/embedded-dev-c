// Урок 7. Телеметрія по UDP: пакет з CRC8 з теми 3 (урок 14) між двома програмами на одному ПК.
// std::net працює однаково на Linux, WSL, macOS і Windows.
// Збірка: rustc --edition 2024 example.rs
// Запуск:  термінал 1: ./example recv 14560
//          термінал 2: ./example send 14560 5
use std::io::{self, ErrorKind};
use std::net::UdpSocket;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

// ---------- формат пакета (тема 3, урок 14): 0xAA 0x55 LEN=24, 24 байти даних LE, CRC8 ----------
const FRAME_LEN: usize = 28;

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

fn pack(t: &Telemetry) -> [u8; FRAME_LEN] {
    let mut out = [0u8; FRAME_LEN];
    out[..3].copy_from_slice(&[0xAA, 0x55, 24]);
    // поля даних - little-endian, побайтово: від порядку байтів комп'ютера не залежить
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

fn i32le(b: &[u8]) -> i32 {
    i32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

// ---------- відправник ----------
fn run_sender(port: u16, count: u16) -> io::Result<()> {
    // порт 0 = "вибери вільний сам" (ефемерний порт відправника)
    let sock = UdpSocket::bind("127.0.0.1:0")?;
    for i in 0..count {
        let t = Telemetry {
            seq: i,
            time_ms: 1000 + u32::from(i) * 200,
            roll_cdeg: -150,
            pitch_cdeg: 230,
            alt_cm: 1000 + i32::from(i) * 50,
            lat_e7: 504501000,
            lon_e7: 305234000,
            sats: 12,
            flags: 0x07,
        };
        let mut frame = pack(&t);
        if i == 3 {
            frame[10] ^= 0x01; // імітуємо перешкоду в каналі: один біт зіпсовано
        }
        // адресу задаємо кортежем (IP, порт) - htons робить std усередині
        let sent = sock.send_to(&frame, ("127.0.0.1", port))?;
        let mark = if i == 3 { " [зіпсовано]" } else { "" };
        println!("надіслано seq={i} ({sent} байтів){mark}");
        thread::sleep(Duration::from_millis(200)); // 5 пакетів за секунду
    }
    Ok(())
}

// ---------- приймач ----------
fn run_receiver(port: u16) -> io::Result<()> {
    // слухаємо тільки локально; до помилки додаємо підказку, що могло статися
    let sock = UdpSocket::bind(("127.0.0.1", port))
        .map_err(|e| io::Error::new(e.kind(), format!("bind: {e} (порт {port} уже зайнятий?)")))?;
    sock.set_read_timeout(Some(Duration::from_secs(3)))?; // чекаємо не довше 3 с
    println!("Слухаю UDP 127.0.0.1:{port} (вихід після 3 с тиші)");

    let (mut ok, mut bad, mut lost) = (0, 0, 0);
    let mut expected: Option<u16> = None;
    let mut buf = [0u8; 256];
    loop {
        let (n, from) = match sock.recv_from(&mut buf) {
            Ok(r) => r,
            // тайм-аут: на Linux це WouldBlock, на Windows - TimedOut
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => break,
            Err(e) => return Err(e),
        };
        let f = &buf[..n];
        if n != FRAME_LEN || f[..3] != [0xAA, 0x55, 24] || crc8(&f[2..27]) != f[27] {
            println!("від {from} {n} Б — ПОМИЛКА CRC/формату, відкинуто");
            bad += 1;
            continue;
        }
        let seq = u16::from_le_bytes([f[3], f[4]]);
        if let Some(exp) = expected {
            if seq > exp {
                lost += seq - exp;
            }
        }
        expected = Some(seq.wrapping_add(1));
        ok += 1;
        let alt = f64::from(i32le(&f[13..])) / 100.0;
        let lat = f64::from(i32le(&f[17..])) / 1e7;
        println!(
            "від {from} seq={seq} alt={alt:.2} м lat={lat:.7} sats={}",
            f[25]
        );
    }
    println!("Прийнято {ok}, з помилкою {bad}, втрачено (за seq) {lost}");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let num = |i: usize| args.get(i).and_then(|s| s.parse::<u16>().ok());
    let result = match (args.get(1).map(String::as_str), num(2), num(3)) {
        (Some("recv"), Some(port), _) => run_receiver(port),
        (Some("send"), Some(port), Some(count)) => run_sender(port, count),
        _ => {
            println!(
                "Використання:\n  {0} recv <порт>\n  {0} send <порт> <кількість>",
                args[0]
            );
            return ExitCode::FAILURE;
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

//! Урок 14. Приймач телеметрії для ПК (Linux / macOS / WSL / Windows): читає послідовний порт,
//! розпізнає і текстові рядки "TEL,...", і бінарні пакети, друкує дані й пише їх у CSV-файл.
//! Розбір пакетів - у крейті `telemetry` (../protocol), тому ж, що збирається в прошивку.
//!
//! Запуск: cargo run --release -- <порт> [--baud 115200] [--out telemetry.csv] [--count N]
//!   Linux / WSL:  cargo run --release -- /dev/ttyUSB0
//!   macOS:        cargo run --release -- /dev/cu.SLAB_USBtoUART   (або /dev/cu.usbserial-XXXX)
//!   Windows:      cargo run --release -- COM5
//! Зупинка - Ctrl+C (наприкінці друкується статистика).

use std::fs::File;
use std::io::{self, BufWriter, Read, Write};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use telemetry::{
    BinaryParser, Corrupt, FLAG_BARO_OK, FLAG_GPS_FIX, FLAG_IMU_OK, Frame, parse_text_line,
};

#[derive(Default)]
struct Stats {
    ok: u64,
    bad: u64,
    lost: u64,
    last_seq: Option<u16>,
}

fn handle(r: Result<Frame, Corrupt>, st: &mut Stats, csv: &mut impl Write) -> io::Result<()> {
    let Ok(t) = r else {
        st.bad += 1;
        return Ok(());
    };
    if let Some(last) = st.last_seq {
        // seq - 16 біт: після 65535 іде 0, wrapping_sub рахує правильно і через перехід
        st.lost += u64::from(t.seq.wrapping_sub(last).wrapping_sub(1));
    }
    st.last_seq = Some(t.seq);
    st.ok += 1;

    let (imu, baro, fix) = (
        t.flags & FLAG_IMU_OK != 0,
        t.flags & FLAG_BARO_OK != 0,
        t.flags & FLAG_GPS_FIX != 0,
    );
    let (roll, pitch, alt) = (
        f64::from(t.roll_cdeg) / 100.0,
        f64::from(t.pitch_cdeg) / 100.0,
        f64::from(t.alt_cm) / 100.0,
    );
    let (lat, lon) = (f64::from(t.lat_e7) / 1e7, f64::from(t.lon_e7) / 1e7);
    println!(
        "#{} t={} мс  крен {roll:.2}  тангаж {pitch:.2}  висота {alt:.2} м  GPS {}{lat:.7}, {lon:.7}  супутн. {}{}{}",
        t.seq,
        t.time_ms,
        if fix { "" } else { "(немає фіксу) " },
        t.sats,
        if imu { "" } else { "  [IMU --]" },
        if baro { "" } else { "  [BARO --]" },
    );
    writeln!(
        csv,
        "{},{},{roll:.2},{pitch:.2},{alt:.2},{lat:.7},{lon:.7},{},{},{},{}",
        t.seq,
        t.time_ms,
        t.sats,
        u8::from(imu),
        u8::from(baro),
        u8::from(fix)
    )?;
    csv.flush() // рядок одразу на диск: якщо приймач впаде, лог "польоту" залишиться
}

fn run(
    port_name: &str,
    baud: u32,
    out_path: &str,
    max_count: u64,
) -> Result<Stats, Box<dyn std::error::Error>> {
    let mut port = serialport::new(port_name, baud)
        .timeout(Duration::from_millis(200)) // read() повертається, навіть якщо даних немає, - щоб помітити Ctrl+C
        .open()
        .map_err(|e| format!("Не можу відкрити {port_name}: {e}"))?;
    let mut csv = BufWriter::new(
        File::create(out_path).map_err(|e| format!("Не можу створити {out_path}: {e}"))?,
    );
    writeln!(
        csv,
        "seq,time_ms,roll_deg,pitch_deg,alt_m,lat,lon,sats,imu_ok,baro_ok,gps_fix"
    )?;

    let stop = Arc::new(AtomicBool::new(false));
    let s = stop.clone();
    ctrlc::set_handler(move || s.store(true, Ordering::Relaxed))?;

    println!("Слухаю {port_name} на {baud} бод, пишу в {out_path} (Ctrl+C - стоп)");
    let mut binary = BinaryParser::new();
    let mut line: Vec<u8> = Vec::with_capacity(256);
    let mut st = Stats::default();
    let mut buf = [0u8; 256];
    let done = |st: &Stats| max_count != 0 && st.ok >= max_count;

    while !stop.load(Ordering::Relaxed) && !done(&st) {
        let n = match port.read(&mut buf) {
            Ok(n) => n,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::TimedOut | io::ErrorKind::Interrupted
                ) =>
            {
                continue;
            }
            Err(e) => return Err(format!("Помилка читання: {e}").into()),
        };
        for &b in &buf[..n] {
            if done(&st) {
                break;
            }
            // 1) Бінарний автомат: у тексті немає байта 0xAA, тож текст його не збиває
            if let Some(r) = binary.feed(b) {
                handle(r, &mut st, &mut csv)?;
                line.clear(); // байти бінарного пакета не мають потрапити в текстовий рядок
                continue;
            }
            // 2) Текстові рядки: збираємо до '\n'; надто довгі - сміття, відкидаємо
            if b != b'\n' {
                if line.len() < 255 {
                    line.push(b);
                } else {
                    line.clear();
                }
                continue;
            }
            let text = String::from_utf8_lossy(&line);
            let text = text.trim_end_matches('\r');
            // Рядок міг початися зі сміття (половина бінарного пакета, лог завантаження):
            // розбираємо від ОСТАННЬОГО входження "TEL,"
            let start = text.rfind("TEL,").unwrap_or(0);
            if let Some(r) = parse_text_line(&text[start..]) {
                handle(r, &mut st, &mut csv)?;
            }
            line.clear();
        }
    }
    Ok(st)
}

fn usage() -> ExitCode {
    eprintln!(
        "Використання: telemetry_rx <порт> [--baud 115200] [--out telemetry.csv] [--count N]"
    );
    eprintln!("  Linux/WSL: /dev/ttyUSB0    macOS: /dev/cu.SLAB_USBtoUART    Windows: COM5");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(port) = args.first() else {
        return usage();
    };
    let (mut baud, mut out, mut count) = (115_200u32, "telemetry.csv".to_string(), 0u64);
    let mut it = args[1..].iter();
    while let Some(flag) = it.next() {
        let ok = match (flag.as_str(), it.next()) {
            ("--baud", Some(v)) => v.parse().map(|v| baud = v).is_ok(),
            ("--out", Some(v)) => {
                out = v.clone();
                true
            }
            ("--count", Some(v)) => v.parse().map(|v| count = v).is_ok(),
            _ => false,
        };
        if !ok {
            return usage();
        }
    }
    match run(port, baud, &out, count) {
        Ok(st) => {
            println!(
                "\nСтатистика: прийнято {}, з помилкою CRC/формату {}, втрачено {}",
                st.ok, st.bad, st.lost
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

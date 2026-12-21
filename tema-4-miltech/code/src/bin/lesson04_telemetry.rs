// Урок 4. Телеметрія: позиція, висота, батарея, режим, ARM.
//
//   cargo run --bin lesson04_telemetry                                   — tcpout:127.0.0.1:5762, 20 с
//   cargo run --bin lesson04_telemetry -- tcpout:127.0.0.1:5762 60       — 60 с
//   cargo run --bin lesson04_telemetry -- serial:/dev/ttyAMA0:921600     — Raspberry Pi на дроні (урок 8)
//   cargo run --bin lesson04_telemetry -- --no-rates                     — НЕ просити частоту
//
// Тут ми розбираємо повідомлення самі (match по варіантах MavMessage), щоб було видно
// кожне поле. У наступних уроках те саме робить src/drone.rs.

use std::process::ExitCode;
use std::time::{Duration, Instant};

use mavlink::{MavHeader, MessageData};
use tema4::drone::{mode_name, result_name};
use tema4::link::{DEFAULT_URL, MavLink};
use tema4::mav::*;

/// Останні відомі значення телеметрії.
#[derive(Default)]
struct Telemetry {
    pos: Option<(f64, f64)>, // широта, довгота
    alt_amsl: f64,
    rel_alt: f64,
    ground_speed: f64,
    heading: f64,
    batt: Option<(i8, f64)>, // відсоток (-1 = невідомо), напруга
    gps_fix: u8,
    sats: u8,
    mode: Option<u32>,
    armed: bool,
}

/// Попросити повідомлення `msgid` з частотою `hz`: COMMAND_LONG(MAV_CMD_SET_MESSAGE_INTERVAL).
/// Відповідь (COMMAND_ACK) не чекаємо тут — вона прийде в головний цикл.
fn request_interval(link: &mut MavLink, msgid: u32, hz: f64) {
    let _ = link.send(&MavMessage::COMMAND_LONG(COMMAND_LONG_DATA {
        command: MavCmd::MAV_CMD_SET_MESSAGE_INTERVAL,
        param1: msgid as f32,      // яке повідомлення
        param2: (1e6 / hz) as f32, // інтервал, мкс
        target_system: link.target_sysid,
        target_component: link.target_compid,
        ..Default::default() // confirmation і param3..7 — нулі
    }));
}

fn handle(link: &mut MavLink, t: &mut Telemetry, h: &MavHeader, msg: &MavMessage) {
    match msg {
        MavMessage::HEARTBEAT(hb) => {
            if hb.mavtype == MavType::MAV_TYPE_GCS {
                return; // HEARTBEAT іншої наземної станції
            }
            let armed = hb
                .base_mode
                .contains(MavModeFlag::MAV_MODE_FLAG_SAFETY_ARMED);
            if t.mode != Some(hb.custom_mode) {
                println!(
                    ">>> Режим: {} ({})",
                    mode_name(hb.custom_mode),
                    hb.custom_mode
                );
            }
            if t.mode.is_none() || armed != t.armed {
                println!(
                    ">>> {}",
                    if armed {
                        "ARMED (мотори увімкнено)"
                    } else {
                        "DISARMED (мотори вимкнено)"
                    }
                );
            }
            t.mode = Some(hb.custom_mode);
            t.armed = armed;
            link.target_sysid = h.system_id as u8;
            link.target_compid = h.component_id;
        }
        MavMessage::GLOBAL_POSITION_INT(p) => {
            if p.lat == 0 && p.lon == 0 {
                t.pos = None; // EKF ще не готовий
                return;
            }
            t.pos = Some((f64::from(p.lat) / 1e7, f64::from(p.lon) / 1e7)); // градуси * 10^7 -> градуси
            t.alt_amsl = f64::from(p.alt) / 1000.0; // мм -> м, над рівнем моря
            t.rel_alt = f64::from(p.relative_alt) / 1000.0; // мм -> м, над домом
            t.ground_speed = f64::from(p.vx).hypot(f64::from(p.vy)) / 100.0; // см/с -> м/с
            t.heading = if p.hdg == u16::MAX {
                0.0
            } else {
                f64::from(p.hdg) / 100.0
            };
        }
        MavMessage::SYS_STATUS(s) => {
            // battery_remaining: -1 = автопілот не знає; напруга мВ -> В
            t.batt = Some((s.battery_remaining, f64::from(s.voltage_battery) / 1000.0));
        }
        MavMessage::GPS_RAW_INT(g) => {
            t.gps_fix = g.fix_type as u8;
            t.sats = g.satellites_visible;
        }
        MavMessage::COMMAND_ACK(a) => {
            println!(
                "COMMAND_ACK: команда {} -> {}",
                a.command as u32,
                result_name(Some(a.result))
            );
        }
        MavMessage::STATUSTEXT(st) => {
            // to_str() зупиняється на першому '\0'; текст рівно 50 байтів — теж коректний
            println!("  [автопілот] {}", st.text.to_str().unwrap_or("?"));
        }
        _ => {}
    }
}

fn print_dashboard(sec: u32, t: &Telemetry) {
    let mut line = format!("[{sec:2}] ");
    match t.pos {
        Some((lat, lon)) => {
            line += &format!(
                "{lat:.6}, {lon:.6} | висота {:.1} м (AMSL {:.1} м) | курс {:.0}° | швидкість {:.1} м/с",
                t.rel_alt, t.alt_amsl, t.heading, t.ground_speed
            )
        }
        None => line += "позиції ще немає",
    }
    match t.batt {
        Some((percent, volts)) if percent >= 0 => {
            line += &format!(" | батарея {percent}% {volts:.2} В")
        }
        _ => line += " | батарея: невідомо",
    }
    println!("{line} | GPS fix {}, супутників {}", t.gps_fix, t.sats);
}

fn main() -> ExitCode {
    let mut url = DEFAULT_URL.to_string();
    let mut seconds = 20;
    let mut rates = true;
    let mut positional = 0;
    for arg in std::env::args().skip(1) {
        if arg == "--no-rates" {
            rates = false;
        } else if positional == 0 {
            url = arg;
            positional += 1;
        } else {
            seconds = arg.parse().unwrap_or(seconds);
        }
    }

    println!("Підключаюся до {url} ...");
    let mut link = match MavLink::open(&url) {
        Ok(link) => link,
        Err(e) => {
            println!("Не вдалося підключитися: {e}");
            println!("Автопілот не знайдено. Чи запущено SITL (або чи підключено дрон)?");
            return ExitCode::FAILURE;
        }
    };
    let mut t = Telemetry::default();

    // Чекаємо HEARTBEAT автопілота до 10 с — щоб знати, кому слати запити
    let start = Instant::now();
    while t.mode.is_none() && start.elapsed() < Duration::from_secs(10) {
        if let Ok(Some((h, msg))) = link.recv(Duration::from_millis(200)) {
            handle(&mut link, &mut t, &h, &msg);
        }
    }
    if t.mode.is_none() {
        println!("Автопілот не знайдено за 10 с (немає HEARTBEAT).");
        return ExitCode::FAILURE;
    }
    println!("Автопілот знайдено (sysid {}).", link.target_sysid);

    if rates {
        // ArduPilot НЕ шле позицію й батарею, поки не попросиш
        request_interval(&mut link, GLOBAL_POSITION_INT_DATA::ID, 2.0);
        request_interval(&mut link, SYS_STATUS_DATA::ID, 1.0);
        request_interval(&mut link, GPS_RAW_INT_DATA::ID, 1.0);
    } else {
        println!("Частоту НЕ просимо (--no-rates).");
    }

    // Головний цикл: читаємо все підряд, раз на секунду друкуємо панель
    let mut next_print = Instant::now() + Duration::from_secs(1);
    let mut sec = 0;
    while sec < seconds {
        match link.recv(Duration::from_millis(100)) {
            Ok(Some((h, msg))) => handle(&mut link, &mut t, &h, &msg),
            Ok(None) => {}
            Err(e) => {
                println!("Зв'язок втрачено: {e}.");
                return ExitCode::FAILURE;
            }
        }
        if Instant::now() >= next_print {
            next_print += Duration::from_secs(1);
            print_dashboard(sec, &t);
            sec += 1;
        }
    }
    println!(
        "Отримано повідомлень: {}, надіслано: {}. Готово.",
        link.msgs_received, link.msgs_sent
    );
    ExitCode::SUCCESS
}

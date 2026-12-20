// Урок 3. Перше підключення до автопілота по MAVLink — «вручну», без нашого модуля link.
//
// Що робить:
//   1) TCP-клієнт: TcpStream::connect до 127.0.0.1:5762 (порт SERIAL1 у SITL);
//   2) раз на секунду надсилає СВІЙ HEARTBEAT (ми — наземна станція, sysid 245);
//   3) читання з тайм-аутом 200 мс, MavlinkReader збирає з байтів пакети;
//   4) знаходить HEARTBEAT автопілота і друкує, хто це;
//   5) 5 секунд рахує, які повідомлення приходять.
//
//   cargo run --bin lesson03_connect                        — 127.0.0.1:5762
//   cargo run --bin lesson03_connect -- --hex               — ще й показати байти перших пакетів
//   cargo run --bin lesson03_connect -- 192.168.1.20:5762   — інша адреса
//
// Те саме, але акуратно запаковане для всіх наступних уроків, — у src/link.rs.

use std::collections::BTreeMap;
use std::io::{ErrorKind, Write};
use std::net::TcpStream;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use mavlink::error::MessageReadError;
use mavlink::{MAVLinkMessageRaw, MavHeader, MavlinkReader, Message};
use tema4::mav::*; // діалект ArduPilot (включає common)

const OUR_SYSID: u8 = 245; // наземна станція курсу
const OUR_COMPID: u8 = MavComponent::MAV_COMP_ID_MISSIONPLANNER as u8;

fn print_hex(title: &str, bytes: &[u8]) {
    let hex: Vec<String> = bytes.iter().map(|b| format!("{b:02X}")).collect();
    println!("{title} ({} Б): {}", bytes.len(), hex.join(" "));
}

/// Наш HEARTBEAT: GCS, без автопілота, без режимів, стан «активний».
fn heartbeat_bytes(seq: u8) -> Vec<u8> {
    let header = MavHeader {
        system_id: OUR_SYSID.into(),
        component_id: OUR_COMPID,
        sequence: seq,
    };
    let hb = MavMessage::HEARTBEAT(HEARTBEAT_DATA {
        custom_mode: 0,
        mavtype: MavType::MAV_TYPE_GCS,
        autopilot: MavAutopilot::MAV_AUTOPILOT_INVALID,
        base_mode: MavModeFlag::empty(),
        system_status: MavState::MAV_STATE_ACTIVE,
        mavlink_version: 3,
    });
    let mut buf = Vec::new();
    mavlink::write_v2_msg(&mut buf, header, &hb).expect("запис у Vec не падає"); // структура -> байти з CRC
    buf
}

/// Показати заголовок отриманого пакета по полях.
fn print_frame(raw: &MAVLinkMessageRaw, name: &str) {
    let (bytes, len, checksum) = match raw {
        MAVLinkMessageRaw::V1(m) => (m.raw_bytes(), m.payload_length(), m.checksum()),
        MAVLinkMessageRaw::V2(m) => (m.raw_bytes(), m.payload_length(), m.checksum()),
    };
    print_hex(&format!("Отримано {name}"), bytes);
    println!(
        "    старт 0x{:02X} ({}), len {len}, seq {}, sysid {}, compid {}, msgid {}, CRC 0x{checksum:04X}",
        bytes[0],
        if bytes[0] == 0xFD {
            "MAVLink 2"
        } else {
            "MAVLink 1"
        },
        raw.sequence(),
        raw.system_id(),
        raw.component_id(),
        raw.message_id()
    );
}

fn main() -> ExitCode {
    let mut show_hex = false;
    let mut addr = "127.0.0.1:5762".to_string();
    for arg in std::env::args().skip(1) {
        if arg == "--hex" {
            show_hex = true;
        } else {
            addr = arg;
        }
    }

    // 1. TCP-клієнт
    println!("Підключаюся до tcp:{addr} ...");
    let mut stream = match TcpStream::connect(&addr) {
        Ok(s) => s,
        Err(e) => {
            println!("Не вдалося підключитися: {e}");
            println!("Автопілот не знайдено. Чи запущено SITL і чи правильний порт (5762)?");
            return ExitCode::FAILURE;
        }
    };
    // Читання чекає дані не довше 200 мс — тоді HEARTBEAT не запізниться (як poll() у C)
    stream
        .set_read_timeout(Some(Duration::from_millis(200)))
        .expect("тайм-аут");
    let mut reader = MavlinkReader::new(stream.try_clone().expect("копія сокета"));

    // 2-4. Цикл: надсилаємо HEARTBEAT, читаємо байти, збираємо пакети
    let mut counts: BTreeMap<u32, (&'static str, u32)> = BTreeMap::new();
    let mut unknown = 0;
    let mut frames_shown = 0;
    let mut found_at: Option<Instant> = None;
    let mut last_hb: Option<Instant> = None;
    let mut seq: u8 = 0;
    let start = Instant::now();

    loop {
        if found_at.is_none() && start.elapsed() > Duration::from_secs(10) {
            println!("Автопілот не знайдено за 10 с. Чи запущено SITL і чи правильний порт?");
            return ExitCode::FAILURE;
        }
        if found_at.is_some_and(|t| t.elapsed() > Duration::from_secs(5)) {
            break;
        }
        if last_hb.is_none_or(|t| t.elapsed() >= Duration::from_secs(1)) {
            let bytes = heartbeat_bytes(seq);
            if show_hex && last_hb.is_none() {
                print_hex("Наш HEARTBEAT", &bytes);
            }
            last_hb = Some(Instant::now());
            seq = seq.wrapping_add(1); // номер пакета по колу 0..255
            if let Err(e) = stream.write_all(&bytes) {
                println!("Не вдалося надіслати HEARTBEAT: {e}");
                return ExitCode::FAILURE;
            }
        }

        // Байти -> пакет: reader пам'ятає пів пакета між викликами і повертає лише кадри з правильною CRC
        let raw = match reader.read_any_raw_message::<MavMessage>() {
            Ok(raw) => raw,
            Err(MessageReadError::Io(e))
                if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
            {
                continue; // тайм-аут — ще раз по колу (і HEARTBEAT вчасно)
            }
            Err(MessageReadError::Io(_)) => {
                println!("З'єднання закрито.");
                return ExitCode::FAILURE;
            }
            Err(_) => {
                unknown += 1;
                continue;
            }
        };
        let Ok(msg) = MavMessage::parse(raw.version(), raw.message_id(), raw.payload()) else {
            unknown += 1; // повідомлення, якого немає в діалекті
            continue;
        };
        if show_hex && frames_shown < 3 {
            print_frame(&raw, msg.message_name());
            frames_shown += 1;
        }
        counts
            .entry(raw.message_id())
            .or_insert((msg.message_name(), 0))
            .1 += 1;

        if let (None, MavMessage::HEARTBEAT(hb)) = (found_at, &msg) {
            if hb.mavtype == MavType::MAV_TYPE_GCS {
                continue; // це інша наземна станція, не автопілот
            }
            found_at = Some(Instant::now());
            let armed = hb
                .base_mode
                .contains(MavModeFlag::MAV_MODE_FLAG_SAFETY_ARMED);
            println!("Автопілот знайдено!");
            println!("  sysid {}, compid {}", raw.system_id(), raw.component_id());
            println!(
                "  тип апарата {} ({}), автопілот {} ({})",
                hb.mavtype as u8,
                if hb.mavtype == MavType::MAV_TYPE_QUADROTOR {
                    "квадрокоптер"
                } else {
                    "інший"
                },
                hb.autopilot as u8,
                if hb.autopilot == MavAutopilot::MAV_AUTOPILOT_ARDUPILOTMEGA {
                    "ArduPilot"
                } else {
                    "інший"
                }
            );
            println!(
                "  custom_mode {} (0 = STABILIZE), {}",
                hb.custom_mode,
                if armed { "ARMED" } else { "DISARMED" }
            );
            println!(
                "  протокол: MAVLink {}",
                if matches!(raw, MAVLinkMessageRaw::V2(_)) {
                    2
                } else {
                    1
                }
            );
            println!("Слухаю 5 с ...");
        }
    }

    // 5. Статистика
    println!("\nmsgid  назва                     кількість за 5 с");
    for (id, (name, n)) in &counts {
        println!("{id:5}  {name:<24}  {n}");
    }
    println!("Нерозпізнаних пакетів: {unknown}");
    println!("Готово.");
    ExitCode::SUCCESS
}

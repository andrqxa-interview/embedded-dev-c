// Урок 6 (опція). Завантажити місію в автопілот протоколом місій MAVLink.
//
//   cargo run --bin lesson06_mission_upload                      — лише завантажити місію-квадрат
//   cargo run --bin lesson06_mission_upload -- --start           — завантажити й виконати в режимі AUTO
//   cargo run --bin lesson06_mission_upload -- --start tcpout:127.0.0.1:5762
//
// Обмін (ми — GCS, автопілот — AP):
//   GCS -> MISSION_COUNT(n)
//   AP  -> MISSION_REQUEST_INT(0)    GCS -> MISSION_ITEM_INT(0)
//   AP  -> MISSION_REQUEST_INT(1)    GCS -> MISSION_ITEM_INT(1)
//   ...
//   AP  -> MISSION_ACK(MAV_MISSION_ACCEPTED)
// Автопілот сам просить пункти по черзі; якщо пакет загубився — попросить ще раз.
// ТІЛЬКИ ДЛЯ SITL.

use std::process::ExitCode;
use std::time::{Duration, Instant};

use tema4::drone::{CopterMode, Drone, Flight, FlightError, finish, result_name};
use tema4::geo::{self, LatLon};
use tema4::link::DEFAULT_URL;
use tema4::mav::*;

const ALT_M: f32 = 15.0;

struct MissionItem {
    command: MavCmd, // MAV_CMD_NAV_WAYPOINT, MAV_CMD_NAV_TAKEOFF ...
    pos: LatLon,
    alt_m: f32, // над домом (frame MAV_FRAME_GLOBAL_RELATIVE_ALT)
}

fn send_item(d: &mut Drone, items: &[MissionItem], seq: u16) -> Flight {
    let it = &items[usize::from(seq)];
    d.link
        .send(&MavMessage::MISSION_ITEM_INT(MISSION_ITEM_INT_DATA {
            x: geo::deg_to_e7(it.pos.lat_deg),
            y: geo::deg_to_e7(it.pos.lon_deg),
            z: it.alt_m,
            seq,
            command: it.command,
            target_system: d.link.target_sysid,
            target_component: d.link.target_compid,
            frame: MavFrame::MAV_FRAME_GLOBAL_RELATIVE_ALT,
            current: 0,
            autocontinue: 1,      // після пункту — до наступного
            ..Default::default()  // param1..4: для WAYPOINT — затримка, радіус ... (0 = типові)
        }))?;
    println!("  -> MISSION_ITEM_INT {seq} ({:?})", it.command);
    Ok(())
}

/// Ok — автопілот відповів MISSION_ACK з MAV_MISSION_ACCEPTED.
fn upload_mission(d: &mut Drone, items: &[MissionItem]) -> Flight {
    let count = items.len() as u16;
    for attempt in 1..=3 {
        d.link.send(&MavMessage::MISSION_COUNT(MISSION_COUNT_DATA {
            count,
            target_system: d.link.target_sysid,
            target_component: d.link.target_compid,
        }))?;
        println!("-> MISSION_COUNT {count} (спроба {attempt})");

        let mut last_activity = Instant::now();
        let mut got_request = false;
        while last_activity.elapsed() < Duration::from_secs(3) {
            let Some((h, msg)) = d.link.recv(Duration::from_millis(100))? else {
                continue;
            };
            if h.system_id != u32::from(d.link.target_sysid) {
                continue;
            }
            let seq = match msg {
                MavMessage::MISSION_REQUEST_INT(r) => r.seq,
                MavMessage::MISSION_ACK(a) => {
                    println!("<- MISSION_ACK, результат {:?}", a.mavtype);
                    return if a.mavtype == MavMissionResult::MAV_MISSION_ACCEPTED {
                        Ok(())
                    } else {
                        Err(FlightError::Timeout("MISSION_ACK ACCEPTED"))
                    };
                }
                _ => continue,
            };
            got_request = true;
            last_activity = Instant::now();
            println!("<- запит пункту {seq}");
            if seq < count {
                send_item(d, items, seq)?;
            }
        }
        if got_request {
            println!("Автопілот замовк посеред обміну.");
            return Err(FlightError::Timeout("MISSION_REQUEST"));
        }
    }
    println!("Немає MISSION_REQUEST: автопілот не підтримує протокол місій (перевір у SITL).");
    Err(FlightError::Timeout("MISSION_REQUEST"))
}

fn run() -> Flight {
    let mut start = false;
    let mut url = DEFAULT_URL.to_string();
    for arg in std::env::args().skip(1) {
        if arg == "--start" {
            start = true;
        } else {
            url = arg;
        }
    }

    let mut d = Drone::connect(&url)?;
    d.request_default_streams()?;
    d.wait_position(90)?;

    // Пункт 0 в ArduPilot — це дім (автопілот його перезапише), далі — наш план
    let here = d.pos.expect("позиція вже є");
    let wp = |n, e| MissionItem {
        command: MavCmd::MAV_CMD_NAV_WAYPOINT,
        pos: geo::offset_m(here, n, e),
        alt_m: ALT_M,
    };
    let items = [
        MissionItem {
            command: MavCmd::MAV_CMD_NAV_WAYPOINT,
            pos: here,
            alt_m: 0.0,
        }, // 0: дім
        MissionItem {
            command: MavCmd::MAV_CMD_NAV_TAKEOFF,
            pos: here,
            alt_m: ALT_M,
        }, // 1: зліт
        wp(20.0, -20.0),
        wp(20.0, 20.0),
        wp(-20.0, 20.0),
        wp(-20.0, -20.0),
        MissionItem {
            command: MavCmd::MAV_CMD_NAV_RETURN_TO_LAUNCH,
            pos: here,
            alt_m: 0.0,
        }, // 6: додому
    ];

    upload_mission(&mut d, &items)?;
    println!(
        "Місію з {} пунктів завантажено. Її видно в GCS (Flight Plan -> Read).",
        items.len()
    );
    if !start {
        return Ok(());
    }

    // Старт: ARM у GUIDED, потім AUTO і MAV_CMD_MISSION_START (ArduCopter не дає ARM в AUTO)
    d.set_mode(CopterMode::Guided, 3000)?;
    d.arm(10, 3000)?;
    d.set_mode(CopterMode::Auto, 3000)?;
    let r = d.command(MavCmd::MAV_CMD_MISSION_START, [0.0; 7], 1500)?;
    println!("MISSION_START: {}", result_name(r));
    d.wait_disarmed(300)
}

fn main() -> ExitCode {
    finish(run())
}

// Урок 4, SITL-вправа. Приладова панель оператора — доповни TODO 1–3.
//
//   cargo run --bin lesson04_dashboard_todo                              — 60 с, tcpout:127.0.0.1:5762
//   cargo run --bin lesson04_dashboard_todo -- tcpout:127.0.0.1:5762 30
//
// Поки програма працює, злітай з GCS (GUIDED -> ARM -> Takeoff 10 м) і полетай далі 100 м.
#![allow(unused)]

use std::process::ExitCode;

use tema4::drone::{Drone, Flight, finish, mode_name};
use tema4::geo::{self, LatLon};
use tema4::link::DEFAULT_URL;

const WARN_DISTANCE_M: f64 = 100.0;

// TODO 1. Відстань від home до поточної позиції pos, м (geo::distance_m).
// Якщо позиції ще немає (pos == None) — None.
fn distance_from(pos: Option<LatLon>, home: LatLon) -> Option<f64> {
    // TODO
    None
}

// TODO 2. Текст про батарею: None -> "невідомо", < 20 -> "КРИТИЧНИЙ", < 40 -> "низький", інакше "норма".
fn battery_text(percent: Option<u8>) -> &'static str {
    // TODO
    "TODO"
}

// TODO 3. Чи треба попередити оператора: дрон у повітрі (armed) і далі WARN_DISTANCE_M,
// або батарея відома і нижче 30 %.
fn need_warning(armed: bool, battery: Option<u8>, distance_m: Option<f64>) -> bool {
    // TODO
    false
}

fn run() -> Flight {
    let mut args = std::env::args().skip(1);
    let url = args.next().unwrap_or(DEFAULT_URL.to_string());
    let seconds: u32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(60);
    let mut d = Drone::connect(&url)?;
    d.request_default_streams()?;
    d.wait_position(90)?;
    let home = d.pos.expect("позиція вже є"); // дім — позиція на старті програми

    for s in 0..seconds {
        let dist = distance_from(d.pos, home);
        println!(
            "[{s:2}] {:<9} {} | висота {:5.1} м | від дому {:>6} м | батарея {:>3}% ({}){}",
            mode_name(d.custom_mode),
            if d.armed { "ARMED   " } else { "DISARMED" },
            d.rel_alt_m,
            dist.map_or("-".to_string(), |m| format!("{m:.1}")),
            d.battery_percent.map_or("-".to_string(), |p| p.to_string()),
            battery_text(d.battery_percent),
            if need_warning(d.armed, d.battery_percent, dist) {
                "  <<< УВАГА"
            } else {
                ""
            }
        );
        d.spin(1000)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    finish(run())
}

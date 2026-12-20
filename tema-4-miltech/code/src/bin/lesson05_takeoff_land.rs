// Урок 5. Зліт на 10 м, зависання, посадка — кожен крок розписано явно.
//
//   cargo run --bin lesson05_takeoff_land                               — tcpout:127.0.0.1:5762
//   cargo run --bin lesson05_takeoff_land -- tcpout:127.0.0.1:5762 15   — зліт на 15 м
//
// Порядок: HEARTBEAT -> частота телеметрії -> позиція (EKF) -> GUIDED -> ARM (з повторами)
//          -> TAKEOFF -> чекати висоту -> висіти -> LAND -> чекати DISARM.
//
// ТІЛЬКИ ДЛЯ SITL. На справжньому дроні — лише з пілотом з пультом напоготові (урок 8).

use std::process::ExitCode;

use tema4::drone::{CopterMode, Drone, Flight, FlightError, finish, result_name};
use tema4::link::DEFAULT_URL;
use tema4::mav::{MavCmd, MavResult};

fn run() -> Flight {
    let mut args = std::env::args().skip(1);
    let url = args.next().unwrap_or(DEFAULT_URL.to_string());
    let alt_m: f32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(10.0);

    let mut d = Drone::connect(&url)?;
    d.request_default_streams()?;
    println!("Чекаю позицію від EKF ...");
    d.wait_position(90)?;

    // 1. Режим GUIDED (4): лише в ньому автопілот слухає наші TAKEOFF і точки
    d.set_mode(CopterMode::Guided, 3000)?;
    println!("Режим GUIDED.");

    // 2. ARM з повторами: перші десятки секунд pre-arm перевірки не пройдені
    let mut armed = false;
    for attempt in 1..=10 {
        let r = d.command(
            MavCmd::MAV_CMD_COMPONENT_ARM_DISARM,
            [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], // param1: 1 = ARM, 0 = DISARM
            1500,
        )?;
        if r == Some(MavResult::MAV_RESULT_ACCEPTED) {
            d.spin(500)?; // дати HEARTBEAT показати ARMED
            armed = d.armed;
        }
        if armed {
            println!("ARM: успішно");
            break;
        }
        println!("ARM: відмова ({}), спроба {attempt}/10", result_name(r));
        d.spin(3000)?; // чекаємо, але читаємо повідомлення!
    }
    if !armed {
        return Err(FlightError::Rejected(
            MavCmd::MAV_CMD_COMPONENT_ARM_DISARM,
            None,
        ));
    }
    d.home = d.pos; // дім = місце ARM

    // 3. Зліт: одразу після ARM (інакше через кілька секунд мотори вимкнуться самі)
    d.command_ok(
        MavCmd::MAV_CMD_NAV_TAKEOFF,
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, alt_m], // param7: висота над домом, м
        1500,
    )?;
    println!("Злітаю на {alt_m:.0} м ...");

    // 4. ACCEPTED — це «почав», а не «злетів». Чекаємо 95 % висоти з тайм-аутом
    let mut reached = false;
    for _ in 0..40 {
        println!("  висота {:.1} м", d.rel_alt_m);
        reached = d.rel_alt_m >= f64::from(alt_m) * 0.95;
        if reached {
            break;
        }
        d.spin(1000)?;
    }
    if reached {
        println!("Висоту набрано, висимо 5 с.");
        d.spin(5000)?;
    } else {
        println!("Висоту не набрано за 40 с — сідаємо.");
    }

    // 5. Посадка: режим LAND (9). Мотори ArduPilot вимкне сам після торкання землі
    d.set_mode(CopterMode::Land, 3000)?;
    println!("LAND: режим увімкнено.");

    // 6. Кінець польоту — коли ARMED зникло з HEARTBEAT
    for _ in 0..60 {
        if !d.armed {
            println!("Сіли, мотори вимкнено. Готово.");
            return Ok(());
        }
        println!("  висота {:.1} м", d.rel_alt_m);
        d.spin(1000)?;
    }
    Err(FlightError::Timeout("посадка за 60 с"))
}

fn main() -> ExitCode {
    finish(run())
}

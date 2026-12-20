// Урок 5. Політ у точку 50 м на північ і 30 м на схід від дому, назад і посадка.
// Усі кроки — готові методи з src/drone.rs.
//
//   cargo run --bin lesson05_goto                                  — tcpout:127.0.0.1:5762
//   cargo run --bin lesson05_goto -- serial:/dev/ttyACM0:115200
//
// ТІЛЬКИ ДЛЯ SITL. На справжньому дроні — лише з пілотом з пультом напоготові (урок 8).

use std::process::ExitCode;

use tema4::drone::{CopterMode, Drone, Flight, finish};
use tema4::geo;
use tema4::link::DEFAULT_URL;

const FLIGHT_ALT_M: f32 = 15.0;

fn fly(d: &mut Drone) -> Flight {
    d.set_mode(CopterMode::Guided, 3000)?;
    d.arm(10, 3000)?;
    d.takeoff(FLIGHT_ALT_M, 40)?;

    let home = d.home.expect("дім запам'ятали під час ARM");
    let target = geo::offset_m(home, 50.0, 30.0);
    println!(
        "Дім:   {:.7}, {:.7} (AMSL {:.1} м)",
        home.lat_deg, home.lon_deg, d.home_amsl_m
    );
    println!(
        "Ціль:  {:.7}, {:.7} (відстань {:.1} м)",
        target.lat_deg,
        target.lon_deg,
        geo::distance_m(home, target)
    );
    println!(
        "У MAVLink: lat {}, lon {} (градуси * 10^7), висота {FLIGHT_ALT_M:.1} м НАД ДОМОМ",
        geo::deg_to_e7(target.lat_deg),
        geo::deg_to_e7(target.lon_deg)
    );

    println!("Летимо до цілі ...");
    d.goto(target, FLIGHT_ALT_M, 2.0, 60)?;
    println!("Прилетіли. Висимо 5 с.");
    d.spin(5000)?;
    println!("Летимо назад до дому ...");
    d.goto(home, FLIGHT_ALT_M, 2.0, 60)
}

fn run() -> Flight {
    let url = std::env::args().nth(1).unwrap_or(DEFAULT_URL.to_string());
    let mut d = Drone::connect(&url)?;
    d.request_default_streams()?;
    println!("Чекаю позицію від EKF ...");
    d.wait_position(90)?;
    println!("Позиція готова.");

    let flight = fly(&mut d);
    if let Err(e) = &flight {
        println!("Політ перервано: {e}");
    }
    // Що б не сталося в повітрі — сідаємо
    if d.armed {
        println!("Сідаємо.");
        d.set_mode(CopterMode::Land, 3000)?;
        d.wait_disarmed(60)?;
        println!(
            "Сіли за {:.1} м від дому. Готово.",
            d.distance_from_home().unwrap_or(-1.0)
        );
    }
    flight
}

fn main() -> ExitCode {
    finish(run())
}

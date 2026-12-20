// Урок 6. Маршрут-квадрат 40 x 40 м навколо дому з контролем батареї, потім RTL.
//
//   cargo run --bin lesson06_route                    — tcpout:127.0.0.1:5762
//
// Маршрут задаємо в метрах від дому (масив PointM), перед польотом переводимо в lat/lon.
// Перед КОЖНОЮ точкою перевіряємо заряд: менше 30 % — переходимо до RTL.
// ТІЛЬКИ ДЛЯ SITL.

use std::process::ExitCode;

use tema4::drone::{CopterMode, Drone, Flight, finish};
use tema4::geo::{self, PointM};
use tema4::link::DEFAULT_URL;

const FLIGHT_ALT_M: f32 = 15.0;
const MIN_BATTERY_PERCENT: u8 = 30;

/// (північ, схід) у метрах від дому
const SQUARE_M: [PointM; 4] = [
    PointM::new(20.0, -20.0),
    PointM::new(20.0, 20.0),
    PointM::new(-20.0, 20.0),
    PointM::new(-20.0, -20.0),
];

/// Довжина маршруту: дім -> точки -> дім.
fn route_length_m(pts: &[PointM]) -> f64 {
    let mut total = 0.0;
    let mut prev = PointM::default();
    for p in pts {
        total += (p.north_m - prev.north_m).hypot(p.east_m - prev.east_m);
        prev = *p;
    }
    total + prev.north_m.hypot(prev.east_m)
}

fn fly_route(d: &mut Drone) -> Flight {
    d.set_mode(CopterMode::Guided, 3000)?;
    d.arm(10, 3000)?;
    d.takeoff(FLIGHT_ALT_M, 40)?;

    // Метри від дому -> lat/lon (дім відомий лише після ARM)
    let home = d.home.expect("дім запам'ятали під час ARM");
    let route: Vec<_> = SQUARE_M
        .iter()
        .map(|p| geo::offset_m(home, p.north_m, p.east_m))
        .collect();

    for (i, wp) in route.iter().enumerate() {
        if let Some(b) = d.battery_percent.filter(|&b| b < MIN_BATTERY_PERCENT) {
            println!("Батарея {b}% < {MIN_BATTERY_PERCENT}% — маршрут перервано, повертаємося.");
            break;
        }
        println!(
            "Точка {}/{}, батарея {}%",
            i + 1,
            route.len(),
            d.battery_percent.unwrap_or(0)
        );
        d.goto(*wp, FLIGHT_ALT_M, 2.0, 60)?;
    }
    Ok(())
}

fn run() -> Flight {
    let url = std::env::args().nth(1).unwrap_or(DEFAULT_URL.to_string());
    let mut d = Drone::connect(&url)?;
    d.request_default_streams()?;
    d.wait_position(90)?;
    println!("Позиція готова.");
    println!(
        "Маршрут: {} точки, довжина з поверненням {:.1} м",
        SQUARE_M.len(),
        route_length_m(&SQUARE_M)
    );

    let flight = fly_route(&mut d);
    if let Err(e) = &flight {
        println!("Маршрут перервано: {e}");
    }
    if !d.armed {
        return flight;
    }
    // RTL (режим 6): набрати RTL_ALT, летіти ПО ПРЯМІЙ додому, сісти
    match d.set_mode(CopterMode::Rtl, 3000) {
        Ok(()) => println!("RTL: режим увімкнено."),
        Err(e) => {
            println!("RTL не ввімкнувся ({e}) — сідаємо на місці.");
            d.set_mode(CopterMode::Land, 3000)?;
        }
    }
    d.wait_disarmed(120)?;
    println!(
        "Сіли за {:.1} м від дому. Готово.",
        d.distance_from_home().unwrap_or(-1.0)
    );
    flight
}

fn main() -> ExitCode {
    finish(run())
}

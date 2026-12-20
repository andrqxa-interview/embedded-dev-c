// Урок 6, SITL-вправа. Маршрут з поверненням за батареєю — РОЗВ'ЯЗОК для викладача.
//
//   cargo run --bin lesson07_params -- BATT_CAPACITY 300       — «маленька батарея»
//   cargo run --bin lesson06_battery_rtl
//   cargo run --bin lesson07_params -- BATT_CAPACITY 5200      — повернути як було!
//
// Дрон літає квадратом 60 x 60 м по колу, поки батарея не впаде нижче MIN_PERCENT,
// тоді повертається RTL. ТІЛЬКИ ДЛЯ SITL.

use std::process::ExitCode;

use tema4::drone::{CopterMode, Drone, Flight, finish};
use tema4::geo::{self, PointM};
use tema4::link::DEFAULT_URL;

const MIN_PERCENT: u8 = 30;
const ALT_M: f32 = 15.0;
const MAX_LAPS: u32 = 5;

// TODO 1. Чи пора повертатися? Так, якщо заряд відомий (Some) і менший за min_percent.
// Невідомий заряд (None) — НЕ причина повертатися (але й не привід летіти далеко: подумай,
// що б ти зробив на справжньому дроні).
fn should_return(battery_percent: Option<u8>, min_percent: u8) -> bool {
    battery_percent.is_some_and(|b| b < min_percent)
}

// TODO 2. Повернутися додому: увімкнути RTL (d.set_mode(CopterMode::Rtl, 3000)); якщо не вийшло —
// LAND. Потім дочекатися DISARM (d.wait_disarmed(120)) і надрукувати відстань від дому.
// Підказка: оператор ? передає помилку нагору, а match дозволяє її обробити.
fn return_home(d: &mut Drone) -> Flight {
    match d.set_mode(CopterMode::Rtl, 3000) {
        Ok(()) => println!("RTL: режим увімкнено."),
        Err(e) => {
            println!("RTL не ввімкнувся ({e}) — LAND.");
            d.set_mode(CopterMode::Land, 3000)?;
        }
    }
    d.wait_disarmed(120)?;
    println!(
        "Сіли за {:.1} м від дому.",
        d.distance_from_home().unwrap_or(-1.0)
    );
    Ok(())
}

fn run() -> Flight {
    let url = std::env::args().nth(1).unwrap_or(DEFAULT_URL.to_string());
    let mut d = Drone::connect(&url)?;
    d.request_default_streams()?;
    d.wait_position(90)?;
    d.set_mode(CopterMode::Guided, 3000)?;
    d.arm(10, 3000)?;
    d.takeoff(ALT_M, 40)?;

    let home = d.home.expect("дім після ARM");
    let square = [
        PointM::new(30.0, -30.0),
        PointM::new(30.0, 30.0),
        PointM::new(-30.0, 30.0),
        PointM::new(-30.0, -30.0),
    ];
    'laps: for lap in 1..=MAX_LAPS {
        for (i, p) in square.iter().enumerate() {
            if should_return(d.battery_percent, MIN_PERCENT) {
                println!(
                    "Батарея {}% < {MIN_PERCENT}% — повертаємося.",
                    d.battery_percent.unwrap_or(0)
                );
                break 'laps; // вийти з обох циклів одразу
            }
            println!(
                "Коло {lap}, точка {}, батарея {}%",
                i + 1,
                d.battery_percent.unwrap_or(0)
            );
            if d.goto(geo::offset_m(home, p.north_m, p.east_m), ALT_M, 2.0, 60)
                .is_err()
            {
                break 'laps;
            }
        }
    }
    return_home(&mut d)
}

fn main() -> ExitCode {
    finish(run())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn return_rule() {
        assert!(should_return(Some(29), 30));
        assert!(!should_return(Some(30), 30));
        assert!(!should_return(None, 30));
    }
}

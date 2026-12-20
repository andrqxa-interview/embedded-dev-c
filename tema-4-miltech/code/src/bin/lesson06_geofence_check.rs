// Урок 6. Власна геозона: коло 80 м навколо дому + заборонений полігон.
//
//   cargo run --bin lesson06_geofence_check                       — лише спостерігати (ти літаєш з GCS), 300 с
//   cargo run --bin lesson06_geofence_check -- --act              — при порушенні ввімкнути RTL
//   cargo run --bin lesson06_geofence_check -- --act --fly        — програма сама злетить і полетить у зону (демо)
//   cargo run --bin lesson06_geofence_check -- --act --fly tcpout:127.0.0.1:5762 120
//
// Це «перший рубіж» (попередити, не планувати маршрут у зону). «Останній рубіж» —
// вбудована геозона ArduPilot (FENCE_*), вона працює на борту навіть без зв'язку.
// ТІЛЬКИ ДЛЯ SITL.

use std::process::ExitCode;

use tema4::drone::{CopterMode, Drone, Flight, finish};
use tema4::geo::{self, PointM};
use tema4::link::DEFAULT_URL;

const CIRCLE_RADIUS_M: f64 = 80.0;

/// Заборонена зона: прямокутник 30..50 м на північ, 10..40 м на схід (вершини по колу).
const NO_FLY: [PointM; 4] = [
    PointM::new(30.0, 10.0),
    PointM::new(30.0, 40.0),
    PointM::new(50.0, 40.0),
    PointM::new(50.0, 10.0),
];

#[derive(Debug, PartialEq)]
enum Zone {
    Ok,
    OutsideCircle,
    NoFly,
}

impl Zone {
    fn check(p: PointM) -> Self {
        if !geo::in_circle(p, PointM::default(), CIRCLE_RADIUS_M) {
            Self::OutsideCircle
        } else if geo::in_polygon(p, &NO_FLY) {
            Self::NoFly
        } else {
            Self::Ok
        }
    }

    fn text(&self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::OutsideCircle => "ЗА МЕЖЕЮ КОЛА",
            Self::NoFly => "У ЗАБОРОНЕНІЙ ЗОНІ",
        }
    }
}

fn run() -> Flight {
    let (mut act, mut fly) = (false, false);
    let mut url = DEFAULT_URL.to_string();
    let mut seconds = 300;
    let mut positional = 0;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--act" => act = true,
            "--fly" => fly = true,
            _ if positional == 0 => {
                url = arg;
                positional += 1;
            }
            _ => seconds = arg.parse().unwrap_or(seconds),
        }
    }

    let mut d = Drone::connect(&url)?;
    d.request_default_streams()?;
    d.wait_position(90)?;
    // Ми не робили ARM самі — беремо дім як позицію на старті програми
    let mut home = d.home.or(d.pos).expect("позиція вже є");

    println!(
        "Стежу {seconds} с. Коло {CIRCLE_RADIUS_M:.1} м, заборонена зона 30..50 м пн / 10..40 м сх.{}",
        if act {
            " Режим --act: при порушенні RTL."
        } else {
            ""
        }
    );

    if fly {
        d.set_mode(CopterMode::Guided, 3000)?;
        d.arm(10, 3000)?;
        d.takeoff(10.0, 40)?;
        home = d.home.expect("дім після ARM");
        let into_zone = geo::offset_m(home, 40.0, 25.0); // точка всередині зони
        println!("Демо: летимо в точку 40 м пн / 25 м сх (всередині зони).");
        d.send_goto(into_zone, 10.0)?; // не чекаємо — стежимо в циклі нижче
    }

    let mut triggered = false; // RTL вмикаємо один раз, щоб оператор міг перехопити керування
    for _ in 0..seconds {
        let pos = d.pos.expect("позиція вже є");
        let p = geo::to_local_m(home, pos);
        let z = Zone::check(p);
        println!(
            "пн {:6.1} м, сх {:6.1} м, від дому {:5.1} м, висота {:4.1} м -> {}",
            p.north_m,
            p.east_m,
            geo::distance_m(home, pos),
            d.rel_alt_m,
            z.text()
        );
        if z != Zone::Ok && act && !triggered && d.armed {
            let ok = d.set_mode(CopterMode::Rtl, 3000).is_ok();
            println!(
                "Порушення! Вмикаю RTL: {}",
                if ok {
                    "успішно"
                } else {
                    "ВІДМОВА"
                }
            );
            triggered = ok;
        }
        if fly && triggered && !d.armed {
            println!("Дрон повернувся і сів. Готово.");
            break;
        }
        d.spin(1000)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    finish(run())
}

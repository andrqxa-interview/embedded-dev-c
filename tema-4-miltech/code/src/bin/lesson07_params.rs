// Урок 7. Читати й змінювати параметри автопілота.
//
//   cargo run --bin lesson07_params                              — прочитати таблицю важливих параметрів
//   cargo run --bin lesson07_params -- WPNAV_SPEED 800           — змінити (8 м/с) і прочитати таблицю
//   cargo run --bin lesson07_params -- RTL_ALT 15                — відмова: це 15 СМ! (захист від помилки одиниць)
//   cargo run --bin lesson07_params -- RTL_ALT 15 --force        — якщо ти справді цього хочеш
//   cargo run --bin lesson07_params -- --url serial:/dev/ttyACM0:115200
//
// Обмін: PARAM_REQUEST_READ(ім'я) -> PARAM_VALUE;  PARAM_SET(ім'я, значення) -> PARAM_VALUE.
// Деякі параметри діють лише після перезавантаження (SCR_ENABLE, SERIALx_PROTOCOL).

use std::process::ExitCode;

use tema4::drone::{Drone, finish};
use tema4::link::DEFAULT_URL;

struct ParamInfo {
    name: &'static str,
    meaning: &'static str,
    safe: (f64, f64), // «розумні межі» — захист від помилки одиниць
}

const PARAMS: &[ParamInfo] = &[
    ParamInfo {
        name: "WPNAV_SPEED",
        meaning: "швидкість між точками, см/с",
        safe: (50.0, 2000.0),
    },
    ParamInfo {
        name: "RTL_ALT",
        meaning: "висота повернення додому, см",
        safe: (200.0, 8000.0),
    },
    ParamInfo {
        name: "LAND_SPEED",
        meaning: "швидкість посадки, см/с",
        safe: (20.0, 200.0),
    },
    ParamInfo {
        name: "DISARM_DELAY",
        meaning: "вимкнути мотори на землі через, с",
        safe: (0.0, 127.0),
    },
    ParamInfo {
        name: "FENCE_ENABLE",
        meaning: "геозона: 0 вимк, 1 увімк",
        safe: (0.0, 1.0),
    },
    ParamInfo {
        name: "FENCE_TYPE",
        meaning: "типи (біти): 1 висота, 2 коло, 4 полігон",
        safe: (0.0, 15.0),
    },
    ParamInfo {
        name: "FENCE_RADIUS",
        meaning: "радіус кола, м",
        safe: (30.0, 10000.0),
    },
    ParamInfo {
        name: "FENCE_ALT_MAX",
        meaning: "максимальна висота, м",
        safe: (10.0, 1000.0),
    },
    ParamInfo {
        name: "BATT_CAPACITY",
        meaning: "ємність батареї, мА*год",
        safe: (100.0, 50000.0),
    },
    ParamInfo {
        name: "BATT_LOW_VOLT",
        meaning: "поріг «низький заряд», В",
        safe: (0.0, 60.0),
    },
    ParamInfo {
        name: "BATT_FS_LOW_ACT",
        meaning: "дія: 0 нічого, 1 LAND, 2 RTL",
        safe: (0.0, 5.0),
    },
    ParamInfo {
        name: "FS_GCS_ENABLE",
        meaning: "failsafe втрати GCS",
        safe: (0.0, 7.0),
    },
    ParamInfo {
        name: "SCR_ENABLE",
        meaning: "Lua-скрипти: 1 увімк",
        safe: (0.0, 1.0),
    },
    ParamInfo {
        name: "SIM_BATT_VOLTAGE",
        meaning: "SITL: напруга батареї, В",
        safe: (0.0, 60.0),
    },
    ParamInfo {
        name: "SIM_WIND_SPD",
        meaning: "SITL: швидкість вітру, м/с",
        safe: (0.0, 30.0),
    },
];

/// Цілі параметри друкуємо без дробу: 1500, а не 1500.000.
fn format_value(v: f32) -> String {
    if (v - v.round()).abs() < 1e-4 {
        format!("{v:.0}")
    } else {
        format!("{v:.3}")
    }
}

fn main() -> ExitCode {
    let mut url = DEFAULT_URL.to_string();
    let mut force = false;
    let mut positional = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--url" => url = args.next().unwrap_or(url),
            "--force" => force = true,
            _ => positional.push(arg),
        }
    }
    let set = match positional.as_slice() {
        [] => None,
        [name, value] => Some((name.clone(), value.clone())),
        _ => {
            println!("Використання: lesson07_params [ІМ'Я ЗНАЧЕННЯ [--force]] [--url АДРЕСА]");
            return ExitCode::FAILURE;
        }
    };

    let mut d = match Drone::connect(&url) {
        Ok(d) => d,
        Err(e) => return finish(Err(e)),
    };
    d.print_text = false;

    if let Some((name, text)) = set {
        let Ok(value) = text.parse::<f64>() else {
            println!("'{text}' — не число");
            return ExitCode::FAILURE;
        };
        if name.len() > 16 {
            println!("Ім'я параметра не довше 16 символів");
            return ExitCode::FAILURE;
        }
        let info = PARAMS.iter().find(|p| p.name == name);
        if let Some(info) = info.filter(|i| !force && !(i.safe.0..=i.safe.1).contains(&value)) {
            println!(
                "{name} = {value} поза розумними межами {}..{} ({}).",
                info.safe.0, info.safe.1, info.meaning
            );
            println!("Перевір одиниці! Якщо впевнений — додай --force.");
            return ExitCode::FAILURE;
        }
        let Ok(Some(old)) = d.param_get(&name, 1000) else {
            println!("Параметра {name} немає (або автопілот не відповів).");
            return ExitCode::FAILURE;
        };
        println!("{name}: було {}", format_value(old));
        let ok = d.param_set(&name, value as f32, 1000).unwrap_or(false);
        println!(
            "{name} = {value} -> {}\n",
            if ok {
                "збережено"
            } else {
                "ПОМИЛКА"
            }
        );
        if !ok {
            return ExitCode::FAILURE;
        }
    }

    println!("Параметр          Значення     Що означає");
    println!("----------------  -----------  ----------------------------------------");
    for p in PARAMS {
        let value = match d.param_get(p.name, 700) {
            Ok(Some(v)) => format_value(v),
            Ok(None) => "-".to_string(), // немає в цій версії / в імітаторі
            Err(e) => return finish(Err(e.into())),
        };
        println!("{:<16}  {value:<12} {}", p.name, p.meaning);
    }
    println!("Готово.");
    ExitCode::SUCCESS
}

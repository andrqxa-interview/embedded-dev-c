// Тема 4, урок 2. Вправи: точка дому для SITL і порти.
// РОЗВ'ЯЗОК для викладача — усі перевірки мають бути [OK].
// Збірка: rustc --edition 2024 lesson02_exercises.rs && ./lesson02_exercises

/// Точка дому SITL: "--home lat,lon,alt,heading"
#[derive(Debug, Clone, Copy, PartialEq)]
struct HomeLoc {
    lat: f64,
    lon: f64,
    alt: f64,
    heading: f64,
}

// Вправа 1 (★): чи коректна точка дому? Широта -90..=90, довгота -180..=180,
// курс від 0 (включно) до 360 (не включно). Висота — будь-яка.
// Підказка: (-90.0..=90.0).contains(&h.lat).
fn valid_home(h: &HomeLoc) -> bool {
    (-90.0..=90.0).contains(&h.lat) && (-180.0..=180.0).contains(&h.lon) && (0.0..360.0).contains(&h.heading)
}

// Вправа 2 (★★): розібрати рядок "50.4501,30.5234,180,0".
// Рівно 4 числа через кому; кожне — part.parse::<f64>(). None, якщо формат неправильний
// АБО точка некоректна (valid_home). Підказка: text.split(',') і оператор ? для Option.
fn parse_home(text: &str) -> Option<HomeLoc> {
    let v: Vec<f64> = text.split(',').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let [lat, lon, alt, heading] = v[..] else { return None };
    let h = HomeLoc { lat, lon, alt, heading };
    valid_home(&h).then_some(h)
}

// Вправа 3 (★): зібрати аргумент "--home 50.4501,30.5234,180,0" (format!, числа через {}).
fn home_arg(h: &HomeLoc) -> String {
    format!("--home {},{},{},{}", h.lat, h.lon, h.alt, h.heading)
}

// Вправа 4 (★★): TCP-порт у SITL: SERIAL0 -> 5760, SERIAL1 -> 5762, SERIAL2 -> 5763.
// Кожен наступний екземпляр SITL (параметр -I1, -I2 ...) додає 10.
// Інший serial_index — None. Підказка: match.
fn sitl_tcp_port(serial_index: u8, instance: u16) -> Option<u16> {
    let base = match serial_index {
        0 => 5760,
        1 => 5762,
        2 => 5763,
        _ => return None,
    };
    Some(base + 10 * instance)
}

fn main() {
    let mut failed = 0;
    let mut check = |ok: bool, name: &str| {
        if ok {
            println!("[OK]   {name}");
        } else {
            println!("[FAIL] {name}");
            failed += 1;
        }
    };

    let kyiv = HomeLoc { lat: 50.4501, lon: 30.5234, alt: 180.0, heading: 0.0 };
    check(valid_home(&kyiv), "1: Київ — коректна точка");
    check(!valid_home(&HomeLoc { lat: 91.0, ..kyiv }), "1: широта 91 — некоректна");
    check(!valid_home(&HomeLoc { heading: 360.0, ..kyiv }), "1: курс 360 — некоректний (має бути < 360)");

    check(parse_home("50.4501,30.5234,180,0") == Some(kyiv), "2: \"50.4501,30.5234,180,0\" розібрано");
    check(
        parse_home("-35.363261,149.165230,584,353").is_some_and(|h| h.heading == 353.0),
        "2: Канберра (від'ємна широта)",
    );
    check(parse_home("50.4501,30.5234,180").is_none(), "2: лише 3 числа — помилка");
    check(parse_home("50.4501,30.5234,180,0,7").is_none(), "2: 5 чисел — помилка");
    check(parse_home("50.4501;30.5234;180;0").is_none(), "2: крапка з комою — помилка");
    check(parse_home("abc,30,180,0").is_none(), "2: не число — помилка");
    check(parse_home("95,30,180,0").is_none(), "2: широта 95 — помилка");

    check(home_arg(&kyiv) == "--home 50.4501,30.5234,180,0", "3: --home 50.4501,30.5234,180,0");

    check(sitl_tcp_port(0, 0) == Some(5760), "4: SERIAL0 -> 5760");
    check(sitl_tcp_port(1, 0) == Some(5762), "4: SERIAL1 -> 5762");
    check(sitl_tcp_port(1, 2) == Some(5782), "4: SERIAL1, екземпляр -I2 -> 5782");
    check(sitl_tcp_port(5, 0).is_none(), "4: SERIAL5 — немає");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

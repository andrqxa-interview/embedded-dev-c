// Тема 4, урок 7. Вправи: параметри ArduPilot — одиниці, param_id без нуля в кінці, файли .param.
// РОЗВ'ЯЗОК для викладача — усі перевірки мають бути [OK].
// Збірка: rustc --edition 2024 lesson07_exercises.rs && ./lesson07_exercises

// Вправа 1 (★): WPNAV_SPEED і RTL_ALT зберігаються в САНТИМЕТРАХ (см/с і см).
// Типова помилка — RTL_ALT = 15, думаючи про метри (вийде 15 см!).
fn cm_to_m(cm: f64) -> f64 {
    cm / 100.0
}

fn m_to_cm(m: f64) -> f64 {
    m * 100.0
}

// Вправа 2 (★★): PARAM_VALUE.param_id — 16 байтів. Якщо ім'я коротше 16, далі йдуть нулі.
// Якщо РІВНО 16 символів — нуля НЕМАЄ зовсім (у C тут strlen читає чужу пам'ять).
// Ім'я — байти до першого 0 або всі 16. Підказка: id.iter().position(|&b| b == 0).
fn param_id_to_string(id: &[u8; 16]) -> String {
    let end = id.iter().position(|&b| b == 0).unwrap_or(16);
    String::from_utf8_lossy(&id[..end]).into_owned()
}

// Вправа 2 (продовження): зворотне — ім'я -> [u8; 16] для PARAM_SET / PARAM_REQUEST_READ.
// Порожнє ім'я або довше 16 байтів — None. Невикористані байти — нулі.
fn param_name_to_id(name: &str) -> Option<[u8; 16]> {
    if name.is_empty() || name.len() > 16 {
        return None;
    }
    let mut id = [0; 16];
    id[..name.len()].copy_from_slice(name.as_bytes());
    Some(id)
}

// Вправа 3 (★★): розібрати рядок файлу параметрів. Mission Planner пише "NAME,VALUE",
// інші — "NAME VALUE" або "NAME\tVALUE". Пробіли на початку/в кінці ігноруй.
// Порожній рядок, коментар ('#' першим непробільним символом), ім'я довше 16,
// немає значення або значення не число — None.
// Підказка: line.trim(), split_once(|c| ...), trim_start_matches(...), parse::<f64>().
fn parse_param_line(line: &str) -> Option<(String, f64)> {
    let line = line.trim();
    if line.starts_with('#') {
        return None;
    }
    let (name, rest) = line.split_once([',', ' ', '\t'])?;
    if name.is_empty() || name.len() > 16 {
        return None;
    }
    let value = rest.trim_start_matches([',', ' ', '\t']).parse().ok()?;
    Some((name.to_string(), value))
}

// Вправа 4 (★★): захист від «товстих пальців»: значення в розумних межах?
//   WPNAV_SPEED 50..=2000 (см/с),  RTL_ALT 200..=8000 (см),  FENCE_RADIUS 30..=10000 (м).
// Невідомий параметр — true (не знаємо меж — не заважаємо).
fn in_safe_range(name: &str, value: f64) -> bool {
    match name {
        "WPNAV_SPEED" => (50.0..=2000.0).contains(&value),
        "RTL_ALT" => (200.0..=8000.0).contains(&value),
        "FENCE_RADIUS" => (30.0..=10000.0).contains(&value),
        _ => true,
    }
}

// Вправа 5 (★★★): FENCE_TYPE — бітова маска: 1 "висота", 2 "коло", 4 "полігон", 8 "мін. висота".
// Повернути назви ввімкнених типів у порядку бітів: mask 7 -> ["висота", "коло", "полігон"].
fn fence_types(mask: u8) -> Vec<&'static str> {
    const NAMES: [&str; 4] = ["висота", "коло", "полігон", "мін. висота"];
    (0..4).filter(|bit| mask & (1 << bit) != 0).map(|bit| NAMES[bit]).collect()
}

fn near(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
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

    check(near(cm_to_m(1500.0), 15.0, 1e-9), "1: RTL_ALT 1500 см -> 15 м");
    check(near(m_to_cm(8.0), 800.0, 1e-9), "1: 8 м/с -> WPNAV_SPEED 800");

    check(param_id_to_string(b"BATT_LOW_TIMER_X") == "BATT_LOW_TIMER_X", "2: 16 символів без нуля -> \"BATT_LOW_TIMER_X\"");
    check(param_id_to_string(b"RTL_ALT\0\0\0\0\0\0\0\0\0") == "RTL_ALT", "2: коротке ім'я -> \"RTL_ALT\"");
    check(param_name_to_id("WPNAV_SPEED") == Some(*b"WPNAV_SPEED\0\0\0\0\0"), "2: \"WPNAV_SPEED\" -> 11 букв і 5 нулів");
    check(param_name_to_id("THIS_NAME_IS_TOO_LONG").is_none(), "2: 21 символ — None");
    check(param_name_to_id("").is_none(), "2: порожнє ім'я — None");

    let is = |line: &str, name: &str, value: f64| parse_param_line(line).is_some_and(|(n, v)| n == name && near(v, value, 1e-9));
    check(is("WPNAV_SPEED,1000", "WPNAV_SPEED", 1000.0), "3: \"WPNAV_SPEED,1000\" (Mission Planner)");
    check(is("  RTL_ALT\t1500  ", "RTL_ALT", 1500.0), "3: таб і пробіли");
    check(is("BATT_LOW_VOLT 10.5\n", "BATT_LOW_VOLT", 10.5), "3: пробіл і \\n у кінці");
    check(parse_param_line("# коментар").is_none(), "3: коментар — None");
    check(parse_param_line("   ").is_none(), "3: порожній рядок — None");
    check(parse_param_line("FENCE_RADIUS,abc").is_none(), "3: не число — None");
    check(parse_param_line("FENCE_RADIUS").is_none(), "3: немає значення — None");

    check(in_safe_range("WPNAV_SPEED", 800.0), "4: WPNAV_SPEED 800 — норма");
    check(!in_safe_range("WPNAV_SPEED", 8.0), "4: WPNAV_SPEED 8 (думали м/с) — небезпечно");
    check(!in_safe_range("RTL_ALT", 15.0), "4: RTL_ALT 15 (думали м) — небезпечно");
    check(in_safe_range("SOMETHING_ELSE", -5.0), "4: невідомий параметр — true");

    check(fence_types(7).join(",") == "висота,коло,полігон", "5: FENCE_TYPE 7 -> висота,коло,полігон");
    check(fence_types(10).join(",") == "коло,мін. висота", "5: FENCE_TYPE 10 -> коло,мін. висота");
    check(fence_types(0).is_empty(), "5: FENCE_TYPE 0 -> порожньо");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

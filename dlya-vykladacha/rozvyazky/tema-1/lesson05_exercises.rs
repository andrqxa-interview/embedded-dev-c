// Урок 5. Розв'язки вправ: умови, match, логічні операції, Option.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises

#[derive(Debug, Clone, Copy, PartialEq)]
enum FlightMode {
    Stabilize,
    Loiter,
    Rtl,
    Land,
}

// Вправа 1 (★★): статус батареї за відсотком заряду.
// >= 50 -> "OK", 20..49 -> "LOW", 0..19 -> "CRITICAL".
// Значення поза 0..100 (помилка датчика) -> "INVALID".
// Спробуй два способи: ланцюжок if / else if і match з діапазонами 50..=100.
fn battery_status(percent: i32) -> &'static str {
    match percent {
        50..=100 => "OK",
        20..=49 => "LOW",
        0..=19 => "CRITICAL",
        _ => "INVALID",
    }
}

// Вправа 2 (★): чи можна злітати? Потрібно все одночасно:
// заряд щонайменше 30%, є GPS fix, мотори заармлені (armed == true).
fn can_take_off(battery: i32, gps_fix: bool, armed: bool) -> bool {
    battery >= 30 && gps_fix && armed
}

// Вправа 3 (★★): назва режиму за символом команди (через match).
// 'S' -> "STABILIZE", 'L' -> "LOITER", 'R' -> "RTL", 'D' -> "LAND".
// Малі літери теж приймаються ('s', 'l', 'r', 'd'). Інше -> "UNKNOWN".
// Підказка: кілька варіантів в одній гілці пишуться через |:  'S' | 's' => ...
fn mode_name(command: char) -> &'static str {
    match command {
        'S' | 's' => "STABILIZE",
        'L' | 'l' => "LOITER",
        'R' | 'r' => "RTL",
        'D' | 'd' => "LAND",
        _ => "UNKNOWN",
    }
}

// Вправа 4 (★★): чи висота в дозволеному коридорі: від min_alt до max_alt ВКЛЮЧНО.
fn in_corridor(altitude: f64, min_alt: f64, max_alt: f64) -> bool {
    altitude >= min_alt && altitude <= max_alt
}

// Вправа 5 (★★★): максимальна дозволена швидкість, м/с.
// Базово 15 м/с. Вітер понад 10 м/с -> ліміт 8 м/с. Вночі (night == true) ліміт
// ще ділиться навпіл (від того, що вийшло). Вітер понад 15 м/с -> 0 (політ заборонено),
// незалежно від часу доби.
fn max_speed(wind: f64, night: bool) -> f64 {
    if wind > 15.0 {
        return 0.0;
    }
    let limit = if wind > 10.0 { 8.0 } else { 15.0 };
    if night { limit / 2.0 } else { limit }
}

// Вправа 6 (★★): перетворити символ команди на режим.
// Ті самі символи, що у вправі 3, але повертаємо Some(FlightMode::...),
// а для невідомого символу - None (а не "UNKNOWN"-рядок).
fn parse_mode(command: char) -> Option<FlightMode> {
    match command {
        'S' | 's' => Some(FlightMode::Stabilize),
        'L' | 'l' => Some(FlightMode::Loiter),
        'R' | 'r' => Some(FlightMode::Rtl),
        'D' | 'd' => Some(FlightMode::Land),
        _ => None,
    }
}

// Вправа 7 (★★★): середній заряд за count вимірювань, сума яких sum.
// Якщо count == 0 - середнього немає: поверни None. Інакше Some(sum / count).
fn average_charge(sum: i32, count: i32) -> Option<i32> {
    if count == 0 { None } else { Some(sum / count) }
}

// Вправа 8 (★★★): чи дозволений перехід між режимами.
// - у Land можна перейти з будь-якого режиму;
// - з Land можна перейти тільки в Stabilize (повторний зліт вручну);
// - Loiter і Rtl вимагають GPS (gps_fix == true);
// - у той самий режим, у якому вже є, "перейти" завжди можна.
// Підказка: match по парі значень: match (from, to) { (_, FlightMode::Land) => true, ... }
fn transition_allowed(from: FlightMode, to: FlightMode, gps_fix: bool) -> bool {
    if from == to {
        return true;
    }
    match (from, to) {
        (_, FlightMode::Land) => true,
        (FlightMode::Land, to) => to == FlightMode::Stabilize,
        (_, FlightMode::Loiter | FlightMode::Rtl) => gps_fix,
        _ => true,
    }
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

    check(battery_status(100) == "OK", "battery_status(100) == OK");
    check(battery_status(50) == "OK", "battery_status(50) == OK (межа)");
    check(battery_status(49) == "LOW", "battery_status(49) == LOW");
    check(battery_status(20) == "LOW", "battery_status(20) == LOW (межа)");
    check(battery_status(0) == "CRITICAL", "battery_status(0) == CRITICAL");
    check(battery_status(101) == "INVALID", "battery_status(101) == INVALID");
    check(battery_status(-5) == "INVALID", "battery_status(-5) == INVALID");

    check(can_take_off(30, true, true), "can_take_off(30, fix, armed)");
    check(!can_take_off(29, true, true), "!can_take_off(29%)");
    check(!can_take_off(90, false, true), "!can_take_off(без GPS)");
    check(!can_take_off(90, true, false), "!can_take_off(не заармлено)");

    check(mode_name('S') == "STABILIZE", "mode_name('S')");
    check(mode_name('r') == "RTL", "mode_name('r')");
    check(mode_name('D') == "LAND", "mode_name('D')");
    check(mode_name('x') == "UNKNOWN", "mode_name('x') == UNKNOWN");

    check(in_corridor(50.0, 30.0, 120.0), "in_corridor(50, 30..120)");
    check(in_corridor(30.0, 30.0, 120.0) && in_corridor(120.0, 30.0, 120.0), "in_corridor на межах");
    check(!in_corridor(120.5, 30.0, 120.0), "!in_corridor(120.5)");
    check(!in_corridor(10.0, 30.0, 120.0), "!in_corridor(10)");

    check((max_speed(5.0, false) - 15.0).abs() < 1e-9, "max_speed(вітер 5, день) == 15");
    check((max_speed(5.0, true) - 7.5).abs() < 1e-9, "max_speed(вітер 5, ніч) == 7.5");
    check((max_speed(12.0, false) - 8.0).abs() < 1e-9, "max_speed(вітер 12, день) == 8");
    check((max_speed(12.0, true) - 4.0).abs() < 1e-9, "max_speed(вітер 12, ніч) == 4");
    check((max_speed(10.0, false) - 15.0).abs() < 1e-9, "max_speed(вітер рівно 10) == 15");
    check((max_speed(16.0, true) - 0.0).abs() < 1e-9, "max_speed(вітер 16) == 0");

    check(parse_mode('L') == Some(FlightMode::Loiter), "parse_mode('L') == Some(Loiter)");
    check(parse_mode('d') == Some(FlightMode::Land), "parse_mode('d') == Some(Land)");
    check(parse_mode('?').is_none(), "parse_mode('?') == None");

    check(average_charge(240, 3) == Some(80), "average_charge(240, 3) == Some(80)");
    check(average_charge(0, 0).is_none(), "average_charge(0, 0) == None (немає вимірювань)");

    use FlightMode::*; // тепер можна писати Land замість FlightMode::Land
    check(transition_allowed(Loiter, Land, false), "Loiter -> Land (завжди)");
    check(transition_allowed(Stabilize, Loiter, true), "Stabilize -> Loiter з GPS");
    check(!transition_allowed(Stabilize, Loiter, false), "Stabilize -> Loiter без GPS заборонено");
    check(!transition_allowed(Land, Rtl, true), "Land -> Rtl заборонено");
    check(transition_allowed(Land, Stabilize, false), "Land -> Stabilize");
    check(transition_allowed(Rtl, Rtl, false), "Rtl -> Rtl (той самий режим)");
    check(transition_allowed(Loiter, Stabilize, false), "Loiter -> Stabilize");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

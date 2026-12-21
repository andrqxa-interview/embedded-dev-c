// Тема 4, урок 9. Вправи: критерії тестів, вибір дії failsafe, чекліст, аналіз журналу.
// РОЗВ'ЯЗОК для викладача — усі перевірки мають бути [OK].
// Збірка: rustc --edition 2024 lesson09_exercises.rs && ./lesson09_exercises
// Це та сама логіка, що в src/bin/lesson09_sitl_test.rs, але БЕЗ симулятора: чисті функції
// перевіряються за мілісекунди. Чим більше логіки в таких функціях — тим більше тестів без SITL.

// Вправа 1 (★): тест пройдено, якщо мотори вимкнено (!armed) і дрон сів не далі max_error_m
// від дому. Відстань None — «невідомо» (немає позиції): тест НЕ пройдено.
fn landed_near_home(distance_from_home_m: Option<f64>, armed: bool, max_error_m: f64) -> bool {
    !armed && distance_from_home_m.is_some_and(|d| d <= max_error_m)
}

#[derive(Debug, PartialEq)]
enum FailsafeAction {
    None,
    Rtl,
    Land,
}

/// Стан дрона для вибору дії failsafe. battery_percent None — невідомо.
struct DroneState {
    in_air: bool,
    gps_ok: bool,
    rc_link: bool,
    gcs_link: bool,
    battery_percent: Option<u8>,
}

// Вправа 2 (★★): яку дію виконати? Перевіряй У ТАКОМУ ПОРЯДКУ (перше правило, що спрацювало):
//   на землі (!in_air)         -> None  (на землі нічого не робимо, просто не злітаємо)
//   немає GPS                  -> Land  (без позиції додому не долетіти — сідаємо на місці)
//   батарея < 15 %             -> Land  (на повернення може не вистачити)
//   батарея < 30 %             -> Rtl
//   немає RC або немає GCS     -> Rtl
//   інакше                     -> None
// Невідома батарея не спричиняє дій за правилами про батарею. Підказка: match з if-гардами.
fn failsafe_action(s: &DroneState) -> FailsafeAction {
    match s.battery_percent {
        _ if !s.in_air => FailsafeAction::None,
        _ if !s.gps_ok => FailsafeAction::Land,
        Some(b) if b < 15 => FailsafeAction::Land,
        Some(b) if b < 30 => FailsafeAction::Rtl,
        _ if !s.rc_link || !s.gcs_link => FailsafeAction::Rtl,
        _ => FailsafeAction::None,
    }
}

struct CheckItem {
    name: &'static str,
    passed: bool,
}

// Вправа 3 (★★): передпольотний чекліст. failed_items — назви непройдених пунктів по черзі.
// preflight_ok — true, якщо ВСІ пункти пройдено. Порожній чекліст — false:
// «нічого не перевіряли» не означає «все добре»!
fn failed_items(items: &[CheckItem]) -> Vec<&'static str> {
    items.iter().filter(|i| !i.passed).map(|i| i.name).collect()
}

fn preflight_ok(items: &[CheckItem]) -> bool {
    !items.is_empty() && items.iter().all(|i| i.passed)
}

struct PointM {
    north_m: f64,
    east_m: f64,
}

// Вправа 4 (★★): найбільша відстань від дому за політ (трек — точки в метрах від дому).
// Порожній трек — 0. Так після польоту перевіряють, чи не порушено геозону.
// Підказка: map + fold(0.0, f64::max).
fn max_distance_from_home(track: &[PointM]) -> f64 {
    track.iter().map(|p| p.north_m.hypot(p.east_m)).fold(0.0, f64::max)
}

// Вправа 5 (★★★): журнал режимів з HEARTBEAT (custom_mode, з повторами), наприклад
//   [4, 4, 6, 6, 6, 9]  (GUIDED, GUIDED, RTL, RTL, RTL, LAND).
// Перевір, що режими expected зустрічаються в observed У ТОМУ Ж ПОРЯДКУ
// (між ними можуть бути інші). Порожній expected — true.
fn modes_in_order(observed: &[u32], expected: &[u32]) -> bool {
    let mut it = observed.iter();
    expected.iter().all(|e| it.any(|o| o == e))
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

    check(landed_near_home(Some(0.6), false, 5.0), "1: 0.6 м, мотори вимкнено — пройдено");
    check(!landed_near_home(Some(0.6), true, 5.0), "1: мотори ще крутяться — не пройдено");
    check(!landed_near_home(Some(7.0), false, 5.0), "1: 7 м від дому — не пройдено");
    check(!landed_near_home(None, false, 5.0), "1: відстань невідома — не пройдено");

    let ok = DroneState { in_air: true, gps_ok: true, rc_link: true, gcs_link: true, battery_percent: Some(80) };
    check(failsafe_action(&ok) == FailsafeAction::None, "2: усе добре — None");
    let ground = DroneState { in_air: false, gps_ok: false, rc_link: false, gcs_link: false, battery_percent: Some(5) };
    check(failsafe_action(&ground) == FailsafeAction::None, "2: на землі — None (навіть з 5 %)");
    check(failsafe_action(&DroneState { gps_ok: false, ..ok }) == FailsafeAction::Land, "2: немає GPS — Land");
    let batt10 = DroneState { rc_link: false, battery_percent: Some(10), ..ok };
    check(failsafe_action(&batt10) == FailsafeAction::Land, "2: 10 % — Land (важливіше за RC)");
    check(failsafe_action(&DroneState { battery_percent: Some(25), ..ok }) == FailsafeAction::Rtl, "2: 25 % — Rtl");
    let no_rc = DroneState { rc_link: false, battery_percent: None, ..ok };
    check(failsafe_action(&no_rc) == FailsafeAction::Rtl, "2: немає RC, батарея невідома — Rtl");
    let unknown = DroneState { battery_percent: None, ..ok };
    check(failsafe_action(&unknown) == FailsafeAction::None, "2: батарея невідома, решта OK — None");

    let item = |name, passed| CheckItem { name, passed };
    let items = [item("пропелери", true), item("GPS 3D Fix", false), item("батарея", true), item("failsafe", false)];
    check(!preflight_ok(&items), "3: є непройдені пункти — false");
    check(failed_items(&items) == ["GPS 3D Fix", "failsafe"], "3: назви непройдених");
    let good = [item("пропелери", true), item("батарея", true)];
    check(preflight_ok(&good) && failed_items(&good).is_empty(), "3: усе пройдено — true");
    check(!preflight_ok(&[]), "3: порожній чекліст — false");

    let pt = |north_m, east_m| PointM { north_m, east_m };
    let track = [pt(0.0, 0.0), pt(30.0, 40.0), pt(60.0, 80.0), pt(10.0, 0.0)];
    check(near(max_distance_from_home(&track), 100.0, 1e-9), "4: найдальша точка — 100 м");
    check(near(max_distance_from_home(&[]), 0.0, 1e-9), "4: порожній трек — 0");

    let log = [0, 4, 4, 6, 6, 6, 9];
    check(modes_in_order(&log, &[4, 6, 9]), "5: GUIDED -> RTL -> LAND — так");
    check(modes_in_order(&log, &[4, 9]), "5: GUIDED -> LAND (між ними RTL) — так");
    check(!modes_in_order(&log, &[6, 4]), "5: RTL -> GUIDED — не той порядок");
    check(modes_in_order(&log, &[]), "5: порожній expected — true");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

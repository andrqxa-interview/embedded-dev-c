// Тема 4, урок 4. Вправи: одиниці телеметрії MAVLink і панель оператора.
// РОЗВ'ЯЗОК для викладача — усі перевірки мають бути [OK].
// Збірка: rustc --edition 2024 lesson04_exercises.rs && ./lesson04_exercises

// Вправа 1 (★): GLOBAL_POSITION_INT: lat/lon — градуси * 10^7 (i32), alt і relative_alt — мм.
// e7_to_deg: 504501000 -> 50.4501.  deg_to_e7: 50.4501 -> 504501000 (ОКРУГЛЕННЯ: .round()!).
// mm_to_m: 15000 -> 15.0.
fn e7_to_deg(e7: i32) -> f64 {
    f64::from(e7) / 1e7
}

fn deg_to_e7(deg: f64) -> i32 {
    (deg * 1e7).round() as i32
}

fn mm_to_m(mm: i32) -> f64 {
    f64::from(mm) / 1000.0
}

// Вправа 2 (★): SYS_STATUS.battery_remaining — i8, 0..100 або -1 («автопілот не знає»).
// Рівень для оператора: від'ємне -> "НЕВІДОМО", < 20 -> "КРИТИЧНИЙ", < 40 -> "НИЗЬКИЙ",
// інакше "НОРМА".
fn battery_level(percent: i8) -> &'static str {
    match percent {
        ..0 => "НЕВІДОМО",
        0..20 => "КРИТИЧНИЙ",
        20..40 => "НИЗЬКИЙ",
        _ => "НОРМА",
    }
}

// Вправа 3 (★★): курс у градусах -> одна з 8 сторін світу:
// "Пн", "ПнСх", "Сх", "ПдСх", "Пд", "ПдЗх", "Зх", "ПнЗх". Сектор — 45°, "Пн" — від 337.5 до 22.5.
// Спершу нормалізуй курс у 0..360 (-90 -> 270, 450 -> 90). Підказка: rem_euclid(360.0).
fn compass_direction(heading_deg: f64) -> &'static str {
    const NAMES: [&str; 8] = ["Пн", "ПнСх", "Сх", "ПдСх", "Пд", "ПдЗх", "Зх", "ПнЗх"];
    let h = heading_deg.rem_euclid(360.0);
    NAMES[((h + 22.5) / 45.0) as usize % 8]
}

// Вправа 4 (★★): швидкості в GLOBAL_POSITION_INT — см/с (i16): vx — північ, vy — схід, vz — ВНИЗ.
// ground_speed: горизонтальна швидкість у м/с (теорема Піфагора, f64::hypot).
// climb_state: vz < -30 -> "набір висоти", vz > 30 -> "зниження", інакше "горизонтально".
fn ground_speed(vx_cm_s: i16, vy_cm_s: i16) -> f64 {
    f64::from(vx_cm_s).hypot(f64::from(vy_cm_s)) / 100.0
}

fn climb_state(vz_cm_s: i16) -> &'static str {
    match vz_cm_s {
        ..-30 => "набір висоти",
        31.. => "зниження",
        _ => "горизонтально",
    }
}

// Вправа 5 (★★): MAV_CMD_SET_MESSAGE_INTERVAL хоче інтервал у МІКРОСЕКУНДАХ (param2).
// 2 Гц -> 500000 мкс; 0.5 Гц -> 2000000. rate_hz <= 0 -> -1 («вимкнути повідомлення»).
fn interval_us(rate_hz: f64) -> f32 {
    if rate_hz <= 0.0 { -1.0 } else { (1e6 / rate_hz) as f32 }
}

// Вправа 6 (★★★): середнє значення, пропускаючи None («ще немає даних»).
// Порожній зріз або всі None — None. Підказка: values.iter().flatten().
fn average_valid(values: &[Option<f64>]) -> Option<f64> {
    let known: Vec<f64> = values.iter().flatten().copied().collect();
    if known.is_empty() { None } else { Some(known.iter().sum::<f64>() / known.len() as f64) }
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

    check(near(e7_to_deg(504501000), 50.4501, 1e-9), "1: 504501000 -> 50.4501°");
    check(near(e7_to_deg(-353632610), -35.363261, 1e-9), "1: від'ємна широта (Канберра)");
    check(deg_to_e7(30.5234) == 305234000, "1: 30.5234° -> 305234000");
    check(deg_to_e7(50.45054971) == 504505497, "1: 50.45054971° -> 504505497 (округлення)");
    check(deg_to_e7(-0.00000006) == -1, "1: -0.00000006° -> -1 (округлення від'ємних)");
    check(near(mm_to_m(195000), 195.0, 1e-9) && near(mm_to_m(-500), -0.5, 1e-9), "1: 195000 мм -> 195 м");

    check(battery_level(-1) == "НЕВІДОМО", "2: -1 -> НЕВІДОМО");
    check(battery_level(15) == "КРИТИЧНИЙ", "2: 15 -> КРИТИЧНИЙ");
    check(battery_level(20) == "НИЗЬКИЙ", "2: 20 -> НИЗЬКИЙ (межа)");
    check(battery_level(100) == "НОРМА", "2: 100 -> НОРМА");

    check(compass_direction(0.0) == "Пн" && compass_direction(350.0) == "Пн", "3: 0° і 350° -> Пн");
    check(compass_direction(90.0) == "Сх" && compass_direction(225.0) == "ПдЗх", "3: 90° -> Сх, 225° -> ПдЗх");
    check(compass_direction(-90.0) == "Зх", "3: -90° -> Зх (нормалізація)");
    check(compass_direction(450.0) == "Сх", "3: 450° -> Сх (нормалізація)");

    check(near(ground_speed(300, 400), 5.0, 1e-9), "4: vx 300, vy 400 см/с -> 5 м/с");
    check(climb_state(-200) == "набір висоти", "4: vz -200 (вгору!) -> набір висоти");
    check(climb_state(150) == "зниження", "4: vz 150 -> зниження");
    check(climb_state(10) == "горизонтально", "4: vz 10 -> горизонтально");

    check((interval_us(2.0) - 500000.0).abs() < 0.5, "5: 2 Гц -> 500000 мкс");
    check((interval_us(0.5) - 2000000.0).abs() < 0.5, "5: 0.5 Гц -> 2000000 мкс");
    check(interval_us(0.0) == -1.0, "5: 0 Гц -> -1 (вимкнути)");

    check(average_valid(&[None, Some(10.0), None, Some(20.0)]) == Some(15.0), "6: [None, 10, None, 20] -> 15");
    check(average_valid(&[None, None]).is_none(), "6: усі None -> None");
    check(average_valid(&[]).is_none(), "6: порожній зріз -> None");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

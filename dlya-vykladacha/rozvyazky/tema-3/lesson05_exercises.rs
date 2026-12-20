// Тема 3, урок 5. Розв'язки вправ: частота таймера, PSC/ARR, заповнення, сервопривід, газ ESC.
// Збірка: rustc --edition 2024 lesson05_exercises.rs && ./lesson05_exercises

// Вправа 1 (★★): частота, яку отримують таймери STM32F4 від шини APB.
// Правило з Reference Manual: якщо подільник APB == 1, таймер отримує PCLK = HCLK;
// інакше - ПОДВОЄНУ частоту шини: 2 * HCLK / apb_div. apb_div буває 1, 2, 4, 8, 16; інше -> 0.
// Наш випадок: HCLK 84 МГц, APB1 /2 -> PCLK1 = 42 МГц, але TIM2..TIM7 отримують 84 МГц.
fn timer_clock_hz(hclk_hz: u32, apb_div: u32) -> u32 {
    match apb_div {
        1 => hclk_hz,
        2 | 4 | 8 | 16 => 2 * (hclk_hz / apb_div),
        _ => 0,
    }
}

// Вправа 2 (★★): PSC і ARR для ШІМ з "тіком" 1 мкс (лічильник 1 МГц):
//   PSC = timer_clock / 1 000 000 - 1,   ARR = 1 000 000 / pwm_hz - 1.
// Поверни None, якщо pwm_hz == 0, частота таймера не ділиться націло на 1 МГц,
// або ARR не влазить у 16 бітів (TIM3, TIM4: максимум 65535). Інакше Some((psc, arr)).
// (SimplePwm в embassy рахує PSC і ARR сам - тут ти робиш те саме вручну.)
fn timer_settings(timer_clock: u32, pwm_hz: u32) -> Option<(u32, u32)> {
    if pwm_hz == 0 || timer_clock == 0 || !timer_clock.is_multiple_of(1_000_000) {
        return None;
    }
    let arr = 1_000_000 / pwm_hz - 1;
    if arr > u32::from(u16::MAX) {
        return None;
    }
    Some((timer_clock / 1_000_000 - 1, arr))
}

// Вправа 3 (★): заповнення ШІМ у відсотках -> значення регістра порівняння CCR
// (те, що записує set_duty_cycle). CCR = (ARR + 1) * duty / 100. duty поза 0..100 обмеж.
fn duty_to_ccr(duty_percent: i32, arr: u32) -> u32 {
    (arr + 1) * duty_percent.clamp(0, 100) as u32 / 100
}

// Вправа 4 (★★): кут сервоприводу 0..180 -> імпульс min_us..max_us (лінійно, цілочисельно).
// Кут поза 0..180 обмеж.
fn angle_to_us(angle: i32, min_us: i32, max_us: i32) -> i32 {
    min_us + (max_us - min_us) * angle.clamp(0, 180) / 180
}

// Вправа 5 (★★): зворотна задача - імпульс у мкс -> кут 0..180 (обмеж імпульс до min_us..max_us).
// Якщо max_us <= min_us - поверни 0.
fn us_to_angle(us: i32, min_us: i32, max_us: i32) -> i32 {
    if max_us <= min_us {
        return 0;
    }
    (us.clamp(min_us, max_us) - min_us) * 180 / (max_us - min_us)
}

// Вправа 6 (★★★): безпечний газ для ESC (імпульс 1000..2000 мкс):
//   - якщо armed == false -> завжди 1000 (мотор стоїть), хоч би що просили;
//   - відсотки поза 0..100 обмеж; 1000 + percent * 10;
//   - результат не більше limit_us (навчальне обмеження стенда).
fn throttle_to_us(percent: i32, armed: bool, limit_us: i32) -> i32 {
    if !armed {
        return 1000;
    }
    (1000 + percent.clamp(0, 100) * 10).min(limit_us)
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

    check(
        timer_clock_hz(84_000_000, 2) == 84_000_000,
        "1: APB1 /2 при HCLK 84 МГц -> таймери 84 МГц",
    );
    check(timer_clock_hz(84_000_000, 1) == 84_000_000, "1: APB2 /1 -> 84 МГц");
    check(
        timer_clock_hz(180_000_000, 4) == 90_000_000,
        "1: 180 МГц, APB1 /4 -> 90 МГц",
    );
    check(timer_clock_hz(84_000_000, 3) == 0, "1: подільника 3 не буває -> 0");

    check(
        timer_settings(84_000_000, 50) == Some((83, 19999)),
        "2: 84 МГц, сервопривід 50 Гц",
    );
    check(
        timer_settings(84_000_000, 1000) == Some((83, 999)),
        "2: 84 МГц, LED 1 кГц",
    );
    check(
        timer_settings(90_000_000, 400) == Some((89, 2499)),
        "2: 90 МГц, ESC 400 Гц",
    );
    check(timer_settings(84_000_000, 0).is_none(), "2: 0 Гц -> None");
    check(
        timer_settings(1_500_000, 50).is_none(),
        "2: 1.5 МГц не ділиться на 1 МГц -> None",
    );
    check(
        timer_settings(84_000_000, 10).is_none(),
        "2: 10 Гц -> ARR 99999 не влазить у 16 бітів",
    );

    check(duty_to_ccr(0, 999) == 0, "3: 0% -> 0");
    check(duty_to_ccr(50, 999) == 500, "3: 50% при ARR 999 -> 500");
    check(
        duty_to_ccr(100, 999) == 1000,
        "3: 100% -> 1000 (CCR > ARR = завжди HIGH)",
    );
    check(
        duty_to_ccr(150, 999) == 1000 && duty_to_ccr(-5, 999) == 0,
        "3: межі обмежуються",
    );

    check(angle_to_us(0, 1000, 2000) == 1000, "4: 0 градусів -> 1000 мкс");
    check(
        angle_to_us(90, 1000, 2000) == 1500,
        "4: 90 градусів -> 1500 мкс (центр)",
    );
    check(angle_to_us(180, 1000, 2000) == 2000, "4: 180 градусів -> 2000 мкс");
    check(angle_to_us(270, 1000, 2000) == 2000, "4: 270 обмежується до 180");
    check(angle_to_us(90, 500, 2400) == 1450, "4: SG90 з діапазоном 500..2400");

    check(us_to_angle(1500, 1000, 2000) == 90, "5: 1500 мкс -> 90");
    check(us_to_angle(900, 1000, 2000) == 0, "5: 900 мкс обмежується до 0");
    check(us_to_angle(1500, 2000, 1000) == 0, "5: неправильні межі -> 0");

    check(
        throttle_to_us(50, false, 1300) == 1000,
        "6: не заармлено -> 1000, мотор стоїть",
    );
    check(throttle_to_us(10, true, 1300) == 1100, "6: 10% -> 1100");
    check(
        throttle_to_us(80, true, 1300) == 1300,
        "6: 80% обрізається навчальним лімітом 1300",
    );
    check(throttle_to_us(-20, true, 2000) == 1000, "6: від'ємний газ -> 1000");
    check(throttle_to_us(100, true, 2000) == 2000, "6: 100% без ліміту -> 2000");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

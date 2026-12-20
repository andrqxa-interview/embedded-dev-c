// Тема 3, урок 6. Розв'язки вправ: АЦП, дільник батареї, заряд LiPo, фільтр, гістерезис.
// Збірка: rustc --edition 2024 lesson06_exercises.rs && ./lesson06_exercises

fn near(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
}

// Вправа 1 (★): сире значення АЦП -> вольти. Роздільність bits (12 -> максимум 4095):
// U = raw * vref / (2^bits - 1). Підказка: 2^bits - 1 = (1u32 << bits) - 1.
fn adc_to_volts(raw: u32, bits: u32, vref: f64) -> f64 {
    f64::from(raw) * vref / f64::from((1u32 << bits) - 1)
}

// Вправа 2 (★★): напруга батареї за напругою на виході дільника (r_top зверху, r_bottom знизу):
// Uбат = Uвих * (r_top + r_bottom) / r_bottom. Якщо r_bottom <= 0 - поверни 0.
fn battery_volts(v_out: f64, r_top: f64, r_bottom: f64) -> f64 {
    if r_bottom <= 0.0 {
        return 0.0;
    }
    v_out * (r_top + r_bottom) / r_bottom
}

// Вправа 3 (★★): відсоток заряду LiPo (спрощено, лінійно за напругою однієї банки):
// 3.5 В на банку = 0 %, 4.2 В = 100 %, обмеж 0..100, округли до найближчого цілого (f64::round).
// cells == 0 -> 0.
fn lipo_percent(pack_volts: f64, cells: u32) -> u32 {
    if cells == 0 {
        return 0;
    }
    let cell = pack_volts / f64::from(cells);
    ((cell - 3.5) / (4.2 - 3.5) * 100.0).clamp(0.0, 100.0).round() as u32
}

// Вправа 4 (★★): експоненційний фільтр (EMA) - ще простіший за ковзне середнє, без буфера:
// нове = старе + alpha * (вимір - старе), alpha 0..1.
fn ema_step(prev: f64, sample: f64, alpha: f64) -> f64 {
    prev + alpha * (sample - prev)
}

// Вправа 5 (★★★): попередження "низький заряд" з гістерезисом (щоб не "блимало" на межі).
// Якщо попередження НЕ горить - вмикаємо, коли напруга банки < threshold.
// Якщо горить - вимикаємо лише коли напруга >= threshold + hysteresis. Поверни новий стан.
fn low_battery_warning(active: bool, cell_v: f64, threshold: f64, hysteresis: f64) -> bool {
    if active {
        cell_v < threshold + hysteresis
    } else {
        cell_v < threshold
    }
}

// Вправа 6 (★★): час одного перетворення АЦП STM32F4 у мікросекундах:
// (sampling_cycles + 12) / f_adc. Наприклад, SampleTime::CYCLES480 при 21 МГц.
// Якщо f_adc == 0 - поверни 0.
fn adc_conversion_us(sampling_cycles: u32, f_adc_hz: u32) -> f64 {
    if f_adc_hz == 0 {
        return 0.0;
    }
    f64::from(sampling_cycles + 12) * 1e6 / f64::from(f_adc_hz)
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

    check(near(adc_to_volts(0, 12, 3.3), 0.0, 1e-9), "1: 0 -> 0 В");
    check(near(adc_to_volts(4095, 12, 3.3), 3.3, 1e-9), "1: 4095 -> 3.3 В");
    check(near(adc_to_volts(2048, 12, 3.3), 1.6504, 1e-3), "1: 2048 -> ~1.65 В");
    check(
        near(adc_to_volts(1023, 10, 5.0), 5.0, 1e-9),
        "1: Arduino Uno 10 біт, 5 В",
    );

    check(
        near(battery_volts(2.93, 33000.0, 10000.0), 12.599, 1e-3),
        "2: 2.93 В на дільнику 33к/10к -> 12.6 В",
    );
    check(
        near(battery_volts(1.0, 10000.0, 10000.0), 2.0, 1e-9),
        "2: дільник навпіл",
    );
    check(battery_volts(1.0, 10000.0, 0.0) == 0.0, "2: r_bottom 0 -> 0");

    check(lipo_percent(12.6, 3) == 100, "3: 12.6 В (3S) = 100%");
    check(lipo_percent(10.5, 3) == 0, "3: 10.5 В (3.5 В/банка) = 0%");
    check(lipo_percent(11.55, 3) == 50, "3: 3.85 В/банка = 50%");
    check(
        lipo_percent(9.0, 3) == 0 && lipo_percent(13.0, 3) == 100,
        "3: межі обмежуються",
    );
    check(lipo_percent(12.0, 0) == 0, "3: 0 банок -> 0");

    check(near(ema_step(10.0, 20.0, 0.5), 15.0, 1e-9), "4: alpha 0.5 - посередині");
    check(
        near(ema_step(10.0, 20.0, 0.0), 10.0, 1e-9),
        "4: alpha 0 - нове значення ігнорується",
    );
    check(near(ema_step(10.0, 20.0, 1.0), 20.0, 1e-9), "4: alpha 1 - без фільтра");
    let v = (0..50).fold(0.0, |v, _| ema_step(v, 12.0, 0.2));
    check(near(v, 12.0, 0.1), "4: за 50 кроків фільтр \"доходить\" до 12");

    check(low_battery_warning(false, 3.45, 3.5, 0.1), "5: 3.45 < 3.5 -> увімкнути");
    check(!low_battery_warning(false, 3.55, 3.5, 0.1), "5: 3.55 - ще норма");
    check(
        low_battery_warning(true, 3.55, 3.5, 0.1),
        "5: вже горить, 3.55 < 3.6 -> лишається",
    );
    check(
        !low_battery_warning(true, 3.65, 3.5, 0.1),
        "5: піднялася до 3.65 -> вимкнути",
    );

    check(
        near(adc_conversion_us(480, 21_000_000), 23.43, 0.01),
        "6: 480 тактів при 21 МГц ~ 23.4 мкс",
    );
    check(
        near(adc_conversion_us(3, 21_000_000), 0.714, 0.001),
        "6: найкоротша вибірка 3 такти ~ 0.71 мкс",
    );
    check(adc_conversion_us(480, 0) == 0.0, "6: f = 0 -> 0");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

// Урок 4. Розв'язки вправ: типи даних, ділення, переповнення.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises

// Вправа 1 (★): наступне значення лічильника пакетів типу u8.
// Після 255 має бути 0. Звичайне current + 1 для 255 аварійно зупинить програму
// (panic "attempt to add with overflow") - потрібен метод, що явно рахує "по колу".
fn next_packet_counter(current: u8) -> u8 {
    current.wrapping_add(1)
}

// Вправа 2 (★): середнє двох цілих чисел як ДРОБОВЕ число.
// average_of_two(3, 4) == 3.5, а не 3. Підказка: a as f64.
fn average_of_two(a: i32, b: i32) -> f64 {
    (a as f64 + b as f64) / 2.0
}

// Вправа 3 (★★): чи переповниться u8, якщо скласти a і b (тобто сума більша за 255)?
// Підказка: a.checked_add(b) повертає None, якщо результат не влазить. .is_none() - перевірка.
fn will_overflow_u8(a: u8, b: u8) -> bool {
    a.checked_add(b).is_none()
}

// Вправа 4 (★★): перетворити сире значення 12-бітного АЦП (0..4095) у вольти (0..3.3 В).
// Формула: volts = raw * 3.3 / 4095. Rust не дасть помножити u16 на f64 напряму -
// спершу перетвори raw у f64.
fn adc_to_volts(raw: u16) -> f64 {
    raw as f64 * 3.3 / 4095.0
}

// Вправа 5 (★★★): перевести висоту в метрах (f64) у сантиметри (i32) з ОКРУГЛЕННЯМ.
// 1.234 м -> 123 см, 0.29 м -> 29 см. Просте (m * 100.0) as i32 для 0.29 дасть 28,
// бо 0.29 * 100 у f64 = 28.999999... Використай метод .round().
fn meters_to_cm(meters: f64) -> i32 {
    (meters * 100.0).round() as i32
}

// Вправа 6 (★★★): скільки байтів займе масив з count значень типу u16?
// Використай std::mem::size_of::<u16>(), а не "магічне" число 2.
fn u16_array_bytes(count: usize) -> usize {
    count * std::mem::size_of::<u16>()
}

// Вправа 7 (★★): температура в десятих частках градуса (i16, як віддає датчик)
// переводиться в градуси: -125 -> -12.5.
fn tenths_to_celsius(tenths: i16) -> f32 {
    tenths as f32 / 10.0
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

    check(next_packet_counter(0) == 1, "next_packet_counter(0) == 1");
    check(next_packet_counter(254) == 255, "next_packet_counter(254) == 255");
    check(next_packet_counter(255) == 0, "next_packet_counter(255) == 0 (переповнення)");

    check((average_of_two(3, 4) - 3.5).abs() < 1e-9, "average_of_two(3, 4) == 3.5");
    check((average_of_two(-1, -2) + 1.5).abs() < 1e-9, "average_of_two(-1, -2) == -1.5");

    check(!will_overflow_u8(100, 155), "will_overflow_u8(100, 155) == false (рівно 255)");
    check(will_overflow_u8(200, 56), "will_overflow_u8(200, 56) == true");
    check(will_overflow_u8(255, 255), "will_overflow_u8(255, 255) == true");

    check((adc_to_volts(4095) - 3.3).abs() < 1e-6, "adc_to_volts(4095) == 3.3");
    check((adc_to_volts(2048) - 1.65040).abs() < 1e-4, "adc_to_volts(2048) ~ 1.6504");

    check(meters_to_cm(1.234) == 123, "meters_to_cm(1.234) == 123");
    check(meters_to_cm(0.29) == 29, "meters_to_cm(0.29) == 29 (округлення)");
    check(meters_to_cm(-0.5) == -50, "meters_to_cm(-0.5) == -50");

    check(u16_array_bytes(10) == 20, "u16_array_bytes(10) == 20");
    check(u16_array_bytes(0) == 0, "u16_array_bytes(0) == 0");

    check((tenths_to_celsius(-125) + 12.5).abs() < 1e-4, "tenths_to_celsius(-125) == -12.5");
    check((tenths_to_celsius(253) - 25.3).abs() < 1e-4, "tenths_to_celsius(253) == 25.3");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

// Урок 7. Розв'язки вправ: функції, параметри, посилання, кортежі.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises

use std::sync::atomic::{AtomicU32, Ordering};

// Вправа 1 (★): обмежити value діапазоном [low, high] (для дробових).
// Напиши через if (у f64 є і готовий метод value.clamp(low, high) - звір з ним).
fn clamp_f64(value: f64, low: f64, high: f64) -> f64 {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

// Вправа 2 (★): помножити значення НА МІСЦІ (через &mut) на коефіцієнт k.
// Функція нічого не повертає, вона змінює змінну, посилання на яку їй передали.
fn scale_in_place(value: &mut f64, k: f64) {
    *value *= k;
}

// Вправа 3 (★): поміняти місцями значення двох змінних.
// (У стандартній бібліотеці це std::mem::swap(a, b) - але напиши сам, через тимчасову змінну.)
#[allow(clippy::manual_swap)] // вправа вимагає тимчасову змінну; ідіоматично — std::mem::swap
fn swap_i32(a: &mut i32, b: &mut i32) {
    let tmp = *a;
    *a = *b;
    *b = tmp;
}

// Вправа 4 (★★): безпечне ділення. Якщо b == 0 — None, інакше Some(a / b) (цілочисельно).
// Порівняй з C: там було bool safe_divide(int a, int b, int *result).
fn safe_divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

// Вправа 5 (★★): перерахувати значення x з діапазону [in_low, in_high] у [out_low, out_high]
// лінійно. Приклад: стік пульта видає 1000..2000 мкс, а нам треба -1.0..1.0:
// map_range(1500.0, 1000.0, 2000.0, -1.0, 1.0) == 0.0.
// Формула: out_low + (x - in_low) * (out_high - out_low) / (in_high - in_low).
// Якщо in_high == in_low — поверни out_low.
fn map_range(x: f64, in_low: f64, in_high: f64, out_low: f64, out_high: f64) -> f64 {
    if in_high == in_low {
        return out_low;
    }
    out_low + (x - in_low) * (out_high - out_low) / (in_high - in_low)
}

// Вправа 6 (★★★): мінімум і максимум з трьох чисел - поверни кортежем (min, max).
fn min_max3(a: i32, b: i32, c: i32) -> (i32, i32) {
    (a.min(b).min(c), a.max(b).max(c))
}

// Вправа 7 (★★): лічильник помилок зв'язку зі static-змінною.
// Кожен виклик збільшує лічильник на 1 і повертає нове значення: 1, 2, 3...
// Підказка: LINK_ERRORS.fetch_add(1, Ordering::Relaxed) повертає СТАРЕ значення.
static LINK_ERRORS: AtomicU32 = AtomicU32::new(0);
fn count_link_error() -> u32 {
    LINK_ERRORS.fetch_add(1, Ordering::Relaxed) + 1
}

// Вправа 8 (★★): той самий лічильник, але без static - стан передається явно.
// Збільш *errors на 1 і поверни нове значення. Так тестувати набагато простіше:
// кожен тест має свій лічильник.
fn count_error_in(errors: &mut u32) -> u32 {
    *errors += 1;
    *errors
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

    check((clamp_f64(5.0, 0.0, 10.0) - 5.0).abs() < 1e-9, "clamp_f64(5, 0..10) == 5");
    check((clamp_f64(-3.0, 0.0, 10.0) - 0.0).abs() < 1e-9, "clamp_f64(-3, 0..10) == 0");
    check((clamp_f64(12.5, 0.0, 10.0) - 10.0).abs() < 1e-9, "clamp_f64(12.5, 0..10) == 10");

    let mut throttle = 0.5;
    scale_in_place(&mut throttle, 1.5);
    check((throttle - 0.75).abs() < 1e-9, "scale_in_place(0.5, 1.5) -> 0.75");

    let mut x = 3;
    let mut y = 7;
    swap_i32(&mut x, &mut y);
    check(x == 7 && y == 3, "swap_i32(3, 7) -> 7, 3");

    check(safe_divide(17, 5) == Some(3), "safe_divide(17, 5) == Some(3)");
    check(safe_divide(17, 0).is_none(), "safe_divide(17, 0) == None");

    check(map_range(1500.0, 1000.0, 2000.0, -1.0, 1.0).abs() < 1e-9, "map_range(1500) == 0.0");
    check((map_range(1000.0, 1000.0, 2000.0, -1.0, 1.0) + 1.0).abs() < 1e-9, "map_range(1000) == -1.0");
    check((map_range(1750.0, 1000.0, 2000.0, 0.0, 100.0) - 75.0).abs() < 1e-9, "map_range(1750, 0..100) == 75");
    check((map_range(5.0, 3.0, 3.0, 10.0, 20.0) - 10.0).abs() < 1e-9, "map_range(in_low == in_high) == out_low");

    check(min_max3(4, -2, 9) == (-2, 9), "min_max3(4, -2, 9) == (-2, 9)");
    check(min_max3(5, 5, 5) == (5, 5), "min_max3(5, 5, 5) == (5, 5)");

    let first = count_link_error();
    let second = count_link_error();
    let third = count_link_error();
    check(first == 1 && second == 2 && third == 3, "count_link_error() -> 1, 2, 3");

    let mut errors = 10;
    let a = count_error_in(&mut errors);
    let b = count_error_in(&mut errors);
    check(a == 11 && b == 12 && errors == 12, "count_error_in(10) -> 11, 12");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

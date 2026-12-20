// Урок 6. Вправи: цикли.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises
#![allow(unused)]

// Вправа 1 (★): сума чисел від 1 до n включно. Якщо n <= 0 — поверни 0.
// Підказка: for i in 1..=n
fn sum_to(n: i32) -> i32 {
    // TODO
    -1
}

// Вправа 2 (★★): перше число в діапазоні [from, to], яке ділиться на k без остачі.
// Якщо такого немає або k <= 0 — поверни None. Використай return всередині циклу.
// first_divisible(10, 20, 7) == Some(14).
fn first_divisible(from: i32, to: i32, k: i32) -> Option<i32> {
    // TODO
    Some(0)
}

// Вправа 3 (★★): за скільки секунд батарея розрядиться до 0, якщо щосекунди
// втрачає drain_per_sec одиниць. Неповна остання секунда рахується як повна:
// seconds_to_empty(10, 3) == Some(4) (10 -> 7 -> 4 -> 1 -> 0).
// Якщо drain_per_sec <= 0 — поверни None (інакше цикл буде нескінченним!).
// Якщо charge <= 0 — Some(0). Розв'яжи циклом while, без формули.
fn seconds_to_empty(charge: i32, drain_per_sec: i32) -> Option<i32> {
    // TODO
    Some(-1)
}

// Вправа 4 (★★): кількість цифр у невід'ємному числі (loop + ділення на 10).
// digit_count(0) == 1, digit_count(4095) == 4. Зверни увагу: для 0 тіло має
// виконатися хоча б раз - як do-while у C. У Rust для цього - loop з break.
fn digit_count(n: u32) -> u32 {
    // TODO
    0
}

// Вправа 5 (★★): найменший степінь двійки, який >= n (розмір буфера).
// next_pow2(5) == 8, next_pow2(8) == 8. Для n <= 1 поверни 1.
// Напиши циклом (у Rust є і готовий метод n.next_power_of_two() - перевір себе ним).
fn next_pow2(n: u32) -> u32 {
    // TODO
    0
}

// Вправа 6 (★★): скільки чисел від 1 до n НЕ діляться ні на 3, ні на 5.
// Використай continue для чисел, які треба пропустити.
fn count_not_div_3_5(n: u32) -> u32 {
    // TODO
    999
}

// Вправа 7 (★★★): скільки клітинок карти (x, y) з цілими координатами від -r до r
// лежать у радіусі r від центру (0, 0), тобто x*x + y*y <= r*r. Вкладені цикли!
// cells_in_radius(0) == 1, cells_in_radius(1) == 5.
fn cells_in_radius(r: i32) -> u32 {
    // TODO
    0
}

// Вправа 8 (★★★): знайти першу клітинку сітки width x height, де висота рельєфу
// terrain(x, y) перевищує max_alt. Обходь рядками: y від 0, усередині x від 0.
// Поверни Some((x, y)) або None. Використай мітку 'outer і break зі значенням
// або просто return з вкладеного циклу.
fn terrain(x: i32, y: i32) -> i32 {
    (x * 7 + y * 13) % 50 // "карта висот" для тесту
}
fn first_peak(width: i32, height: i32, max_alt: i32) -> Option<(i32, i32)> {
    // TODO
    Some((-1, -1))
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

    check(sum_to(10) == 55, "sum_to(10) == 55");
    check(sum_to(1) == 1, "sum_to(1) == 1");
    check(sum_to(0) == 0 && sum_to(-5) == 0, "sum_to(0) і sum_to(-5) == 0");

    check(first_divisible(10, 20, 7) == Some(14), "first_divisible(10, 20, 7) == Some(14)");
    check(first_divisible(10, 13, 7).is_none(), "first_divisible(10, 13, 7) == None");
    check(first_divisible(1, 5, 0).is_none(), "first_divisible(k = 0) == None");

    check(seconds_to_empty(10, 3) == Some(4), "seconds_to_empty(10, 3) == Some(4)");
    check(seconds_to_empty(9, 3) == Some(3), "seconds_to_empty(9, 3) == Some(3)");
    check(seconds_to_empty(0, 3) == Some(0), "seconds_to_empty(0, 3) == Some(0)");
    check(seconds_to_empty(10, 0).is_none(), "seconds_to_empty(10, 0) == None");

    check(digit_count(0) == 1, "digit_count(0) == 1");
    check(digit_count(7) == 1, "digit_count(7) == 1");
    check(digit_count(4095) == 4, "digit_count(4095) == 4");
    check(digit_count(100000) == 6, "digit_count(100000) == 6");

    check(next_pow2(5) == 8, "next_pow2(5) == 8");
    check(next_pow2(8) == 8, "next_pow2(8) == 8");
    check(next_pow2(1) == 1 && next_pow2(0) == 1, "next_pow2(1) і next_pow2(0) == 1");
    check(next_pow2(1000) == 1024, "next_pow2(1000) == 1024");

    check(count_not_div_3_5(15) == 8, "count_not_div_3_5(15) == 8");
    check(count_not_div_3_5(0) == 0, "count_not_div_3_5(0) == 0");

    check(cells_in_radius(0) == 1, "cells_in_radius(0) == 1");
    check(cells_in_radius(1) == 5, "cells_in_radius(1) == 5");
    check(cells_in_radius(2) == 13, "cells_in_radius(2) == 13");
    check(cells_in_radius(10) == 317, "cells_in_radius(10) == 317");

    check(first_peak(10, 10, 45) == Some((7, 0)), "first_peak(10, 10, 45) == Some((7, 0))");
    check(first_peak(3, 3, 45).is_none(), "first_peak(3, 3, 45) == None");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

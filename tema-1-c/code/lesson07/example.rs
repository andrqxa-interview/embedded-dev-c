// Урок 7. Функції: параметри, повернення значення, посилання &mut, кортежі, static.
// Збірка: rustc --edition 2024 example.rs && ./example

use std::sync::atomic::{AtomicU32, Ordering};

// Функція без результату (повертає "порожнє" значення ())
fn print_header(title: &str) {
    println!("=== {title} ===");
}

// Обмежити значення діапазоном [low, high]. Результат - останній вираз без ;
fn clamp_int(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        return low; // ранній вихід
    }
    if value > high {
        return high;
    }
    value
}

// Передача за значенням: функція отримує КОПІЮ, оригінал не зміниться
fn try_reset(mut counter: i32) {
    println!("  на вході try_reset: counter = {counter}");
    counter = 0;
    println!("  всередині try_reset: counter = {counter}");
}

// Передача через змінюване посилання: функція змінює оригінал
fn reset(counter: &mut i32) {
    *counter = 0;
}

// Два результати одразу - кортеж
fn split_minutes(total_sec: u32) -> (u32, u32) {
    (total_sec / 60, total_sec % 60)
}

// Результат, якого може не бути, - Option замість "bool + вихідний параметр"
fn percent_from_mah(remaining: u32, capacity: u32) -> Option<u32> {
    if capacity == 0 {
        return None;
    }
    Some(remaining * 100 / capacity)
}

// Лічильник, що живе між викликами: static + атомарний тип (безпечний навіть з потоків і переривань)
static NEXT_ID: AtomicU32 = AtomicU32::new(0);
fn next_packet_id() -> u32 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed) + 1
}

fn main() {
    print_header("Повернення значення");
    println!("банка 4S при 16.4 В: {:.2} В", cell_voltage(16.4, 4));
    println!("clamp_int(1800, 1000, 2000) = {}", clamp_int(1800, 1000, 2000));
    println!("clamp_int(2300, 1000, 2000) = {}", clamp_int(2300, 1000, 2000));

    print_header("Значення проти посилання");
    let mut packets = 42;
    try_reset(packets);
    println!("після try_reset: packets = {packets}");
    reset(&mut packets); // &mut packets - змінюване посилання на packets
    println!("після reset(&mut packets): packets = {packets}");

    print_header("Кортеж і Option замість вихідних параметрів");
    let (min, sec) = split_minutes(1530);
    println!("політ: {min} хв {sec} с");
    match percent_from_mah(1100, 2200) {
        Some(p) => println!("заряд: {p}%"),
        None => println!("помилка вхідних даних"),
    }
    if percent_from_mah(1100, 0).is_none() {
        println!("ємність 0: результату немає");
    }

    print_header("Блок - теж вираз");
    let cells = {
        let pack = 16.4;
        let per_cell = 4.1;
        (pack / per_cell) as u32 // значення блоку
    };
    println!("банок: {cells}");

    print_header("static між викликами");
    for _ in 0..3 {
        println!("пакет id={}", next_packet_id());
    }
}

// Порядок функцій у файлі не важливий: прототипи не потрібні
fn cell_voltage(pack_voltage: f64, cells: u32) -> f64 {
    if cells == 0 {
        return 0.0;
    }
    pack_voltage / cells as f64
}

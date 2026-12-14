// Урок 4. Змінні, типи даних, переповнення.
// Збірка: rustc --edition 2024 example.rs && ./example

use std::mem::size_of;

const MAX_ALTITUDE_M: i32 = 120; // константа: обчислюється під час компіляції, має тип

fn main() {
    let motor_count = 4; // незмінна змінна (за замовчуванням усі такі)
    let altitude: f64 = 35.7; // висота, м
    let pack_voltage: f32 = 15.4; // напруга батареї, В
    let gps_fix = true; // є GPS fix?
    let mode = 'L'; // режим: L = Loiter

    println!("=== Змінні ===");
    println!("Моторів: {motor_count}, висота: {altitude:.1} м, ліміт: {MAX_ALTITUDE_M} м");
    println!("Напруга: {pack_voltage:.2} В, GPS: {gps_fix}, режим: {mode}");

    println!("=== Розміри типів (size_of, байти) ===");
    println!(
        "u8={} i16={} i32={} i64={} usize={}",
        size_of::<u8>(),
        size_of::<i16>(),
        size_of::<i32>(),
        size_of::<i64>(),
        size_of::<usize>()
    );
    println!("f32={} f64={} bool={} char={}", size_of::<f32>(), size_of::<f64>(), size_of::<bool>(), size_of::<char>());

    println!("=== Діапазони ===");
    println!("u8:  {} .. {}", u8::MIN, u8::MAX);
    println!("i16: {} .. {}", i16::MIN, i16::MAX);
    println!("u32: {} .. {}", u32::MIN, u32::MAX);

    println!("=== Переповнення лічильника u8 ===");
    let mut packet_counter: u8 = 254; // mut - значення можна змінювати
    for _ in 0..3 {
        println!("пакет №{packet_counter}");
        packet_counter = packet_counter.wrapping_add(1); // після 255 знову 0 - навмисно
    }
    println!("255 + 1 через checked_add:    {:?}", 255u8.checked_add(1));
    println!("250 + 10 через saturating_add: {}", 250u8.saturating_add(10));

    println!("=== Ділення ===");
    let total_mah = 5000;
    let minutes = 3;
    println!("5000 / 3 = {} (цілі: остача відкидається)", total_mah / minutes);
    println!("5000 % 3 = {} (остача)", total_mah % minutes);
    println!("5000.0 / 3 = {:.3}", total_mah as f64 / minutes as f64);

    println!("=== Точність дробових ===");
    let f: f32 = 0.1;
    let d: f64 = 0.1;
    println!("f32 0.1 = {f:.20}");
    println!("f64 0.1 = {d:.20}");
    println!("0.1 + 0.2 == 0.3? {}", if 0.1 + 0.2 == 0.3 { "так" } else { "ні" });

    println!("=== Перетворення типів ===");
    let speed = 12.9_f64;
    println!("12.9 as i32 = {} (відкидання)", speed as i32);
    println!("12.9.round() = {} (округлення)", speed.round());
    println!("40000 as i16 = {} (не влазить!)", 40000_i32 as i16);
    println!("i16::try_from(40000) = {:?}", i16::try_from(40000_i32));
}

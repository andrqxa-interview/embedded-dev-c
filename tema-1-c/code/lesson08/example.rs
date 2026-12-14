// Урок 8. Масиви, зрізи, вектори і рядки.
// Збірка: rustc --edition 2024 example.rs && ./example

use std::fmt::Write; // дає write! для запису у String

const CELL_COUNT: usize = 4;

// Зріз &[f64] знає свою довжину - окремий параметр count не потрібен
fn average(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sum = 0.0;
    for v in values {
        sum += v;
    }
    Some(sum / values.len() as f64)
}

fn main() {
    println!("=== Масив ===");
    let cells: [f64; CELL_COUNT] = [4.12, 4.08, 3.71, 4.10];
    for (i, v) in cells.iter().enumerate() {
        println!("банка {}: {v:.2} В", i + 1);
    }
    if let Some(avg) = average(&cells) {
        println!("середня: {avg:.3} В");
    }
    println!("size_of_val(&cells) = {} байт, елементів: {}", std::mem::size_of_val(&cells), cells.len());
    println!("get(7) = {:?} (немає такого елемента)", cells.get(7));

    println!("=== Зріз: частина масиву ===");
    let last_two = &cells[2..];
    println!("банки 3..4: {last_two:?}, середня {:.3}", average(last_two).unwrap_or(0.0));

    println!("=== Двовимірний масив: маршрут (x, y) ===");
    let route: [[i32; 2]; 3] = [[0, 0], [100, 0], [100, 50]];
    for (i, p) in route.iter().enumerate() {
        println!("точка {i}: x={} y={}", p[0], p[1]);
    }

    println!("=== Vec: масив, що росте ===");
    let mut log: Vec<u16> = Vec::new();
    for rpm in [1200, 1350, 1410] {
        log.push(rpm);
    }
    println!("{} записів: {log:?}, останній {:?}", log.len(), log.last());

    println!("=== Рядки: &str і String ===");
    let base: &str = "SKY"; // позичений текст (тут - зашитий у програму)
    let mut callsign = String::from(base); // власний рядок у купі, можна змінювати
    callsign.push_str("-7");
    println!("позивний \"{callsign}\", довжина {} байт", callsign.len());
    println!("== \"SKY-7\"? {}", if callsign == "SKY-7" { "так" } else { "ні" });

    println!("=== format! і write!: збираємо рядок телеметрії ===");
    let line = format!("ALT={:.1};BAT={};GPS={}", 120.5, 87, 1);
    println!("{line} ({} символів)", line.len());
    let mut report = String::new();
    write!(report, "mode={}", "RTL").unwrap();
    println!("{report}");

    println!("=== parse: рядок -> число ===");
    let mah: Result<u32, _> = "1450".parse();
    let bad: Result<u32, _> = "14x0".parse::<u32>();
    println!("\"1450\" -> {mah:?}");
    println!("\"14x0\" -> {bad:?}");
    let alt: f64 = " 35.75 ".trim().parse().unwrap_or(0.0);
    println!("висота {alt} м");

    println!("=== Розбір NMEA через split ===");
    let nmea = "$GPGGA,123519,4807.038,N,01131.000,E,1,08";
    for (i, field) in nmea.split(',').enumerate().take(4) {
        println!("поле {i}: {field}");
    }

    println!("=== UTF-8: байти проти символів ===");
    let word = "Дрон";
    println!("\"{word}\": {} байт, {} символи", word.len(), word.chars().count());
    for b in "$GPG".bytes() {
        print!("{}({b}) ", b as char);
    }
    println!();
}

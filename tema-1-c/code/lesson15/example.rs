// Урок 15. Замикання, ітератори і колекції.
// Збірка: rustc --edition 2024 example.rs && ./example

use std::collections::HashMap;

// Власний ітератор: зворотний відлік до старту
struct Countdown {
    left: u32,
}

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        Some(self.left + 1)
    }
}

// Функція, що приймає замикання
fn retry<F: FnMut() -> bool>(mut attempt: F, max: u32) -> Option<u32> {
    for i in 1..=max {
        if attempt() {
            return Some(i);
        }
    }
    None
}

// Функція, що повертає замикання
fn make_scaler(k: f64) -> impl Fn(f64) -> f64 {
    move |x| x * k
}

fn main() {
    println!("=== Замикання ===");
    let limit = 120.0;
    let too_high = |alt: f64| alt > limit; // захоплює limit з оточення
    println!("130 м вище ліміту? {}", too_high(130.0));

    let mut calls = 0;
    let result = retry(
        || {
            calls += 1; // змінює захоплену змінну - це FnMut
            calls >= 3
        },
        5,
    );
    println!("з'єднання на спробі {result:?}, викликів {calls}");

    let to_feet = make_scaler(3.28084);
    println!("120 м = {:.1} футів", to_feet(120.0));

    println!("=== Ітератори: ланцюжок ===");
    let cells = [4.12, 4.08, 3.61, 4.10, 3.55, 4.05];
    let weak: Vec<(usize, f64)> = cells
        .iter()
        .enumerate() // (індекс, &значення)
        .filter(|(_, v)| **v < 3.7) // лише слабкі банки
        .map(|(i, v)| (i + 1, *v)) // номер з 1
        .collect();
    println!("слабкі банки: {weak:?}");
    let total: f64 = cells.iter().sum();
    let min = cells.iter().copied().fold(f64::INFINITY, f64::min);
    println!("сума {total:.2} В, мінімум {min:.2} В");
    println!("усі вище 3.5 В? {}", cells.iter().all(|&v| v > 3.5));
    println!("перша нижче 3.6 В: {:?}", cells.iter().position(|&v| v < 3.6));

    println!("=== windows і zip ===");
    let alts = [0.0, 12.0, 30.0, 41.0, 40.0];
    let climbs: Vec<f64> = alts.windows(2).map(|w| w[1] - w[0]).collect();
    println!("набір висоти по кроках: {climbs:?}");
    let names = ["WP1", "WP2", "WP3"];
    let dist = [120, 85, 230];
    for (n, d) in names.iter().zip(dist) {
        println!("  {n}: {d} м");
    }

    println!("=== filter_map: розбір з пропуском сміття ===");
    let raw = "1200,1350,err,1410,,1390";
    let rpm: Vec<u16> = raw.split(',').filter_map(|s| s.parse().ok()).collect();
    println!("{rpm:?}");

    println!("=== Ліниві ітератори ===");
    let evens = (1..).filter(|n| n % 2 == 0).take(4); // нескінченний діапазон - але take(4)
    println!("{:?}", evens.collect::<Vec<_>>());

    println!("=== Власний ітератор ===");
    let launch: Vec<String> = Countdown { left: 3 }.map(|n| n.to_string()).collect();
    println!("{} СТАРТ", launch.join(" "));

    println!("=== HashMap: лічильник режимів ===");
    let log = ["LOITER", "RTL", "LOITER", "LAND", "LOITER"];
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for mode in log {
        *counts.entry(mode).or_insert(0) += 1;
    }
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("{sorted:?}");
}

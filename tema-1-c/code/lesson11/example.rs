// Урок 11. Обробка помилок: Result, ?, власні типи помилок, паніка, відлагодження.
// Збірка: rustc --edition 2024 -g example.rs && ./example
// Баг для відлагодження: ./example --bug

use std::fmt;
use std::fs;

// Власний тип помилки: усі причини, з яких висоту не вдалося розібрати
#[derive(Debug, PartialEq)]
enum AltError {
    Empty,
    NotNumber,
    OutOfRange(u32),
}

// Display - як показати помилку людині
impl fmt::Display for AltError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AltError::Empty => write!(f, "порожній рядок"),
            AltError::NotNumber => write!(f, "не число"),
            AltError::OutOfRange(v) => write!(f, "{v} м поза межами 0..=10000"),
        }
    }
}

const MAX_ALT_M: u32 = 10_000;

fn parse_altitude(text: &str) -> Result<u32, AltError> {
    if text.is_empty() {
        return Err(AltError::Empty);
    }
    let value: u32 = text.parse().map_err(|_| AltError::NotNumber)?; // ? - "якщо Err, поверни його"
    if value > MAX_ALT_M {
        return Err(AltError::OutOfRange(value));
    }
    Ok(value)
}

// ? працює ланцюжком: перша ж помилка повертається викликачу
fn climb_between(from: &str, to: &str) -> Result<u32, AltError> {
    let a = parse_altitude(from)?;
    let b = parse_altitude(to)?;
    Ok(b.saturating_sub(a))
}

fn percent_from_mah(remaining: u32, capacity: u32) -> u32 {
    assert!(capacity > 0, "ємність має бути додатною, отримано {capacity}");
    remaining * 100 / capacity
}

// Функція з НАВМИСНИМ багом: виходить за межі масиву
fn average_cells_buggy(cells: &[f64]) -> f64 {
    let mut sum = 0.0;
    for i in 0..=cells.len() {
        // БАГ: має бути 0..cells.len()
        sum += cells[i];
    }
    sum / cells.len() as f64
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--bug") {
        let cells = [4.10, 4.05, 3.98, 4.02];
        println!("Середня напруга: {:.4}", average_cells_buggy(&cells));
        return;
    }

    println!("=== Result ===");
    for input in ["120", "12a", "", "99999", "99999999999999999999"] {
        match parse_altitude(input) {
            Ok(v) => println!("{input:?} -> {v} м"),
            Err(e) => println!("{input:?} -> помилка: {e}"),
        }
    }

    println!("=== ? ланцюжком ===");
    println!("climb_between(\"35\", \"120\") = {:?}", climb_between("35", "120"));
    println!("climb_between(\"35\", \"x\")   = {:?}", climb_between("35", "x"));

    println!("=== Помилки ОС ===");
    match fs::read_to_string("no_such_log.csv") {
        Ok(text) => println!("прочитано {} байт", text.len()),
        Err(e) => eprintln!("no_such_log.csv: {e}"), // eprintln! - у stderr
    }

    println!("=== dbg! ===");
    let raw = 2048u32;
    let volts = dbg!(raw) as f64 * 3.3 / 4095.0;
    println!("{volts:.3} В");

    println!("=== assert! ===");
    println!("1100 з 2200 мА·год = {}%", percent_from_mah(1100, 2200));
    println!("Готово");
}

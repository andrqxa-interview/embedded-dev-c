// Урок 1. Швидкість алгоритму: рахуємо кроки.
// Збірка: rustc --edition 2024 example.rs && ./example

use std::time::Instant;

const MAX_N: usize = 4000;

// O(1): відповідь за один крок, хоч би скільки було даних
fn steps_constant(_n: u64) -> u64 {
    1
}

// O(log n): щоразу ділимо задачу навпіл
fn steps_log(mut n: u64) -> u64 {
    let mut steps = 0;
    while n > 1 {
        n /= 2;
        steps += 1;
    }
    steps
}

// O(n): один прохід по всіх даних
fn steps_linear(n: u64) -> u64 {
    let mut steps = 0;
    for _ in 0..n {
        steps += 1;
    }
    steps
}

// O(n²): кожен елемент порівнюємо з кожним
fn steps_quadratic(n: u64) -> u64 {
    let mut steps = 0;
    for _ in 0..n {
        for _ in 0..n {
            steps += 1;
        }
    }
    steps
}

// O(n): сума всіх показів висоти
fn sum_all(data: &[i32]) -> i64 {
    let mut sum = 0;
    for &x in data {
        sum += x as i64;
    }
    sum
}

// O(n²): скільки пар однакових показів (кожен з кожним)
fn count_equal_pairs(data: &[i32]) -> u64 {
    let mut pairs = 0;
    for i in 0..data.len() {
        for j in i + 1..data.len() {
            if data[i] == data[j] {
                pairs += 1;
            }
        }
    }
    pairs
}

fn main() {
    let mut altitudes = [0i32; MAX_N]; // 16 КБ на стеку - для ПК це дрібниця

    println!("=== Кількість кроків ===");
    println!("n\tO(1)\tO(logn)\tO(n)\tO(n^2)");
    let sizes = [10u64, 100, 1000];
    for n in sizes {
        println!(
            "{n}\t{}\t{}\t{}\t{}",
            steps_constant(n),
            steps_log(n),
            steps_linear(n),
            steps_quadratic(n)
        );
    }

    println!("\n=== Вимірюємо час (у тебе числа будуть інші) ===");
    for n in [1000usize, 2000, 4000] {
        for (i, a) in altitudes[..n].iter_mut().enumerate() {
            *a = (i % 50) as i32; // "показ висоти" від 0 до 49
        }
        let data = &altitudes[..n];

        let t0 = Instant::now();
        let sum = sum_all(data);
        let t1 = Instant::now();
        let pairs = count_equal_pairs(data);
        let t2 = Instant::now();

        println!(
            "n={n}  сума={sum} за {} мкс  пари={pairs} за {} мкс",
            (t1 - t0).as_micros(),
            (t2 - t1).as_micros()
        );
    }

    println!("\n=== Що це означає для мікроконтролера 168 МГц ===");
    let ops_per_us = 168.0; // грубо: 1 проста операція за такт
    let loop_budget_us = 2500.0; // цикл керування 400 Гц = 2.5 мс
    for n in sizes {
        let us_linear = n as f64 / ops_per_us;
        let us_quadratic = (n * n) as f64 / ops_per_us;
        let warn = if us_quadratic > loop_budget_us {
            "  <- НЕ влазить у 2500 мкс!"
        } else {
            ""
        };
        println!("n={n}: O(n) ~ {us_linear:.1} мкс, O(n^2) ~ {us_quadratic:.1} мкс{warn}");
    }
}

// Урок 1. Розв'язки вправ: швидкість алгоритму.
// Збірка: rustc --edition 2024 lesson01_exercises.rs && ./lesson01_exercises

// Вправа 1 (★). Лінійний пошук, який рахує кроки.
// Шукаємо value у data зліва направо. Повертаємо, скільки елементів ми ПЕРЕГЛЯНУЛИ
// (порівняли) до знаходження включно. Якщо не знайшли - переглянули всі: data.len().
fn search_steps(data: &[i32], value: i32) -> usize {
    let mut steps = 0;
    for &x in data {
        steps += 1;
        if x == value {
            break;
        }
    }
    steps
}

// Вправа 2 (★). Сума 1 + 2 + ... + n за O(1) - формулою, БЕЗ циклу.
// Підказка: n * (n + 1) / 2. Для n <= 0 повертай 0.
fn sum_to_n(n: i64) -> i64 {
    if n <= 0 { 0 } else { n * (n + 1) / 2 }
}

// Вправа 3 (★★). Скільки разів можна поділити n навпіл (цілочисельно), поки не стане 1.
// Це і є log2(n), округлений вниз. halvings(1) == 0, halvings(8) == 3, halvings(9) == 3.
// Для n <= 1 повертай 0. (Готовий метод n.ilog2() - для перевірки себе.)
fn halvings(n: u64) -> u32 {
    let mut n = n;
    let mut count = 0;
    while n > 1 {
        n /= 2;
        count += 1;
    }
    count
}

// Вправа 4 (★★). Оцінка кількості операцій за типом складності.
// kind: 'c' - O(1), 'g' - O(log n) (використай halvings), 'l' - O(n), 'q' - O(n²).
// Для невідомого kind повертай None. Підказка: match по char.
fn estimate_ops(kind: char, n: u64) -> Option<u64> {
    match kind {
        'c' => Some(1),
        'g' => Some(halvings(n) as u64),
        'l' => Some(n),
        'q' => Some(n * n),
        _ => None,
    }
}

// Вправа 5 (★★). Чи встигне алгоритм у бюджет часу на мікроконтролері?
// ops - кількість операцій, mhz - частота (168 для STM32F446, 1 операція = 1 такт),
// budget_us - бюджет у мікросекундах. Час = ops / mhz мкс.
// Повертай true, якщо час <= бюджету.
fn fits_budget(ops: u64, mhz: f64, budget_us: f64) -> bool {
    ops as f64 / mhz <= budget_us
}

// Вправа 6 (★★★). Чи є в лозі однакові номери повідомлень?
// Перевір кожну пару (O(n²)) - так, повільно, зате просто.
// Порожній зріз і зріз з одного елемента - дублікатів немає.
fn has_duplicate(ids: &[i32]) -> bool {
    for i in 0..ids.len() {
        for j in i + 1..ids.len() {
            if ids[i] == ids[j] {
                return true;
            }
        }
    }
    false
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

    let msg_log = [5, 8, 13, 21, 34];
    check(search_steps(&msg_log, 5) == 1, "1: перший елемент за 1 крок");
    check(search_steps(&msg_log, 21) == 4, "1: четвертий елемент за 4 кроки");
    check(
        search_steps(&msg_log, 99) == 5,
        "1: не знайдено -> переглянули всі 5",
    );
    check(
        search_steps(&[], 1) == 0 && search_steps(&[1], 1) == 1,
        "1: порожній зріз -> 0 кроків",
    );

    check(sum_to_n(10) == 55, "2: сума до 10 = 55");
    check(
        sum_to_n(1_000_000) == 500_000_500_000,
        "2: сума до мільйона (без переповнення)",
    );
    check(
        sum_to_n(0) == 0 && sum_to_n(-5) == 0 && sum_to_n(1) == 1,
        "2: n <= 0 -> 0",
    );

    check(
        halvings(0) == 0 && halvings(1) == 0,
        "3: halvings(0) = halvings(1) = 0",
    );
    check(halvings(8) == 3, "3: halvings(8) = 3");
    check(halvings(9) == 3, "3: halvings(9) = 3");
    check(halvings(1_000_000) == 19, "3: halvings(1000000) = 19");

    check(estimate_ops('c', 1000) == Some(1), "4: O(1)");
    check(estimate_ops('g', 1024) == Some(10), "4: O(log n), n=1024");
    check(estimate_ops('l', 1000) == Some(1000), "4: O(n)");
    check(estimate_ops('q', 1000) == Some(1_000_000), "4: O(n^2)");
    check(estimate_ops('x', 1000).is_none(), "4: невідомий тип -> None");

    check(
        fits_budget(1000, 168.0, 2500.0),
        "5: 1000 операцій влазять у 2.5 мс",
    );
    check(
        !fits_budget(1_000_000, 168.0, 2500.0) && fits_budget(0, 168.0, 1.0),
        "5: мільйон операцій НЕ влазить у 2.5 мс",
    );
    check(
        fits_budget(420_000, 168.0, 2500.0),
        "5: рівно 2500 мкс - ще влазить",
    );

    check(!has_duplicate(&[]), "6: порожній -> немає");
    check(!has_duplicate(&[7]), "6: один елемент -> немає");
    check(has_duplicate(&[3, 1, 4, 1, 5]), "6: є дублікат 1");
    check(has_duplicate(&[9, 2, 6, 9]), "6: дублікат на краях");
    check(!has_duplicate(&[1, 2, 3, 4]), "6: усі різні");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

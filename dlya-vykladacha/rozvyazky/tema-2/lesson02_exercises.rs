// Урок 2. Розв'язки вправ: пошук, сума, мінімум і максимум.
// Збірка: rustc --edition 2024 lesson02_exercises.rs && ./lesson02_exercises

// Вправа 1 (★). Середня напруга батареї (В) у зрізі volts.
// Для порожнього зрізу повертай 0.0.
fn average_voltage(volts: &[f64]) -> f64 {
    if volts.is_empty() {
        return 0.0;
    }
    volts.iter().sum::<f64>() / volts.len() as f64
}

// Вправа 2 (★). Індекс ПЕРШОГО показу заряду, нижчого за threshold (%).
// Якщо такого немає - None.
fn find_first_below(battery: &[i32], threshold: i32) -> Option<usize> {
    battery.iter().position(|&b| b < threshold)
}

// Вправа 3 (★). Скільки показів висоти в діапазоні [low, high] (межі включно).
// Підказка: (low..=high).contains(&a).
fn count_in_range(altitude: &[i32], low: i32, high: i32) -> usize {
    altitude.iter().filter(|&&a| (low..=high).contains(&a)).count()
}

// Вправа 4 (★★). Індекси мінімуму і максимуму за ОДИН прохід.
// Якщо однакових мінімумів (максимумів) кілька - бери ПЕРШИЙ.
// Для порожнього зрізу - None. Інакше Some(MinMax { .. }).
// Увага: готовий max_by_key при однакових значеннях повертає ОСТАННІЙ - перевір сам.
#[derive(Debug, PartialEq)]
struct MinMax {
    min_index: usize,
    max_index: usize,
}

fn find_min_max(data: &[i32]) -> Option<MinMax> {
    if data.is_empty() {
        return None;
    }
    let mut mm = MinMax {
        min_index: 0,
        max_index: 0,
    };
    for (i, &x) in data.iter().enumerate().skip(1) {
        if x < data[mm.min_index] {
            mm.min_index = i;
        }
        if x > data[mm.max_index] {
            mm.max_index = i;
        }
    }
    Some(mm)
}

// Вправа 5 (★★). Найбільший набір висоти за одну секунду:
// максимум різниці altitude[i] - altitude[i-1]. Може бути від'ємним, якщо дрон
// тільки знижувався. Якщо елементів менше двох - повертай 0.
// Підказка: altitude.windows(2) дає пари сусідів [a, b].
fn max_climb(altitude: &[i32]) -> i32 {
    altitude.windows(2).map(|w| w[1] - w[0]).max().unwrap_or(0)
}

// Вправа 6 (★★★). Найдовша серія ПІДРЯД показів, вищих за threshold.
// Наприклад, [5, 50, 60, 10, 70, 80, 90, 3] при threshold = 40 -> 3 (70, 80, 90).
fn longest_run_above(data: &[i32], threshold: i32) -> usize {
    let mut best = 0;
    let mut run = 0;
    for &x in data {
        if x > threshold {
            run += 1;
            best = best.max(run);
        } else {
            run = 0;
        }
    }
    best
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

    check(
        (average_voltage(&[12.6, 12.4, 12.2]) - 12.4).abs() < 1e-9,
        "1: середнє 12.6/12.4/12.2 = 12.4",
    );
    check(average_voltage(&[]) == 0.0, "1: порожній зріз -> 0");
    check((average_voltage(&[11.1]) - 11.1).abs() < 1e-9, "1: один елемент");

    let battery = [100, 90, 80, 70, 60, 50];
    check(
        find_first_below(&battery, 75) == Some(3),
        "2: перший < 75% на індексі 3",
    );
    check(find_first_below(&battery, 101) == Some(0), "2: межа на початку");
    check(
        find_first_below(&battery, 50).is_none(),
        "2: рівно 50 - НЕ нижче 50 -> None",
    );
    check(find_first_below(&[], 50).is_none(), "2: порожній -> None");

    let alt = [0, 10, 50, 100, 150, 100, 40];
    check(
        count_in_range(&alt, 50, 100) == 3,
        "3: [50, 100] -> 3 (межі включно)",
    );
    check(count_in_range(&alt, 200, 300) == 0, "3: нічого не потрапило");
    check(count_in_range(&[], 0, 10) == 0, "3: порожній -> 0");

    let mm = find_min_max(&[30, 10, 50, 10, 50]);
    check(
        mm == Some(MinMax {
            min_index: 1,
            max_index: 2,
        }),
        "4: перші мінімум (1) і максимум (2)",
    );
    let neg = find_min_max(&[-5, -20, -1]);
    check(
        neg == Some(MinMax {
            min_index: 1,
            max_index: 2,
        }),
        "4: від'ємні числа",
    );
    check(find_min_max(&[]).is_none(), "4: порожній -> None");

    check(
        max_climb(&[0, 5, 15, 18, 40, 41]) == 22,
        "5: найбільший набір 22 м/с",
    );
    check(max_climb(&[100, 90, 85, 84]) == -1, "5: лише зниження -> -1");
    check(
        max_climb(&[7]) == 0 && max_climb(&[]) == 0,
        "5: менше двох елементів -> 0",
    );

    check(
        longest_run_above(&[5, 50, 60, 10, 70, 80, 90, 3], 40) == 3,
        "6: серія 70, 80, 90",
    );
    check(
        longest_run_above(&[50, 60, 70], 40) == 3,
        "6: серія до самого кінця",
    );
    check(longest_run_above(&[1, 2, 3], 40) == 0, "6: жодного -> 0");
    check(
        longest_run_above(&[41, 40, 41], 40) == 1,
        "6: рівно поріг не рахується",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

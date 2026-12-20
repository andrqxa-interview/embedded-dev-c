// Урок 3. Сортування та бінарний пошук.
// Збірка: rustc --edition 2024 example.rs && ./example

use std::cmp::Ordering;

fn print_array(label: &str, v: &[i32]) {
    print!("{label}");
    for x in v {
        print!(" {x}");
    }
    println!();
}

// Сортування бульбашкою: великі числа "спливають" у кінець
fn bubble_sort(v: &mut [i32]) {
    let mut swaps = 0;
    for pass in 1..v.len() {
        for i in 0..v.len() - pass {
            if v[i] > v[i + 1] {
                v.swap(i, i + 1);
                swaps += 1;
            }
        }
        print_array(&format!("  прохід {pass}:"), v);
    }
    println!("  обмінів: {swaps}");
}

// Сортування вставками: беремо наступну "карту" і вставляємо на своє місце
fn insertion_sort(v: &mut [i32]) {
    for i in 1..v.len() {
        let current = v[i];
        let mut j = i;
        while j > 0 && v[j - 1] > current {
            v[j] = v[j - 1]; // зсуваємо більший елемент праворуч
            j -= 1;
        }
        v[j] = current;
    }
}

// Функція порівняння: каже, у якому порядку стоять a і b
fn cmp_int_asc(a: &i32, b: &i32) -> Ordering {
    a.cmp(b) // Less, Equal або Greater
}

fn cmp_int_desc(a: &i32, b: &i32) -> Ordering {
    b.cmp(a) // поміняли аргументи - отримали спадання
}

struct Waypoint {
    name: &'static str,
    distance_m: u32, // відстань від точки старту, м
}

// Бінарний пошук: індекс target або None. Зріз МАЄ бути відсортований.
// Шукаємо в напіввідкритому [left, right): так right ніколи не стає "мінус один".
fn binary_search(v: &[i32], target: i32) -> Option<usize> {
    let mut left = 0;
    let mut right = v.len();
    let mut step = 0;
    while left < right {
        let mid = left + (right - left) / 2;
        step += 1;
        println!(
            "  крок {step}: left={left} right={right} mid={mid} (v[mid]={})",
            v[mid]
        );
        match v[mid].cmp(&target) {
            Ordering::Equal => return Some(mid),
            Ordering::Less => left = mid + 1, // шукане правіше
            Ordering::Greater => right = mid, // шукане лівіше
        }
    }
    None
}

// Перший індекс, де v[i] >= x; якщо такого немає - v.len()
fn lower_bound(v: &[i32], x: i32) -> usize {
    let mut left = 0;
    let mut right = v.len();
    while left < right {
        let mid = left + (right - left) / 2;
        if v[mid] < x {
            left = mid + 1;
        } else {
            right = mid;
        }
    }
    left
}

fn main() {
    println!("=== Бульбашка ===");
    let mut a = [42, 7, 19, 3, 25];
    print_array("  до:", &a);
    bubble_sort(&mut a);

    println!("\n=== Вставки ===");
    let mut b = [42, 7, 19, 3, 25];
    insertion_sort(&mut b);
    print_array("  після:", &b);

    println!("\n=== Готове сортування ===");
    let mut c = [120, 95, 118, 0, 61, 104];
    c.sort_unstable();
    print_array("  sort_unstable:", &c);
    c.sort_unstable_by(cmp_int_desc);
    print_array("  за спаданням:", &c);

    let mut route = [
        Waypoint {
            name: "WP-A",
            distance_m: 850,
        },
        Waypoint {
            name: "WP-B",
            distance_m: 120,
        },
        Waypoint {
            name: "WP-C",
            distance_m: 430,
        },
    ];
    route.sort_unstable_by_key(|w| w.distance_m);
    print!("  точки за відстанню:");
    for w in &route {
        print!(" {}({})", w.name, w.distance_m);
    }
    println!();

    // Вказівник на функцію: змінна, яка зберігає функцію
    let cmp: fn(&i32, &i32) -> Ordering = cmp_int_asc;
    println!(
        "  cmp(5, 9) = {:?}, cmp(9, 5) = {:?}, cmp(5, 5) = {:?}",
        cmp(&5, &9),
        cmp(&9, &5),
        cmp(&5, &5)
    );

    println!("\n=== Бінарний пошук ===");
    let times = [0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65, 70, 75];
    println!("Шукаємо 55 серед {} міток часу:", times.len());
    println!("  результат: {:?}", binary_search(&times, 55));
    println!("Шукаємо 33:");
    println!("  результат: {:?}", binary_search(&times, 33));

    println!("\n=== binary_search зі стандартної бібліотеки ===");
    println!("times.binary_search(&45) = {:?}", times.binary_search(&45));
    println!(
        "times.binary_search(&33) = {:?}  <- не знайдено, але вставляти треба на індекс 7",
        times.binary_search(&33)
    );

    println!("\n=== lower_bound ===");
    let lb = lower_bound(&times, 33);
    println!("Перша мітка >= 33: {} (індекс {lb})", times[lb]);
    println!(
        "Перша мітка >= 100: індекс {} = len(), тобто немає",
        lower_bound(&times, 100)
    );
    println!(
        "partition_point(|&t| t < 33) = {}",
        times.partition_point(|&t| t < 33)
    );
}

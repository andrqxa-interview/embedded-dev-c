// Урок 3. Розв'язки вправ: сортування та бінарний пошук.
// Збірка: rustc --edition 2024 lesson03_exercises.rs && ./lesson03_exercises

use std::cmp::Ordering;

// Вправа 1 (★). Відсортуй v за зростанням БУЛЬБАШКОЮ (без sort).
// Поверни кількість обмінів, які знадобились. Обмін - v.swap(i, j).
// Увага: v.len() - 1 для порожнього зрізу - паніка переповнення.
fn bubble_sort(v: &mut [i32]) -> usize {
    let mut swaps = 0;
    for pass in 1..v.len() {
        for i in 0..v.len() - pass {
            if v[i] > v[i + 1] {
                v.swap(i, i + 1);
                swaps += 1;
            }
        }
    }
    swaps
}

// Вправа 2 (★★). Відсортуй v за зростанням ВСТАВКАМИ (без sort).
fn insertion_sort(v: &mut [i32]) {
    for i in 1..v.len() {
        let current = v[i];
        let mut j = i;
        while j > 0 && v[j - 1] > current {
            v[j] = v[j - 1];
            j -= 1;
        }
        v[j] = current;
    }
}

// Вправа 3 (★★). Бінарний пошук: індекс target у ВІДСОРТОВАНОМУ v або None.
// Не використовуй v.binary_search - напиши цикл з left/right/mid.
fn binary_search(v: &[i32], target: i32) -> Option<usize> {
    let (mut left, mut right) = (0, v.len());
    while left < right {
        let mid = left + (right - left) / 2;
        match v[mid].cmp(&target) {
            Ordering::Equal => return Some(mid),
            Ordering::Less => left = mid + 1,
            Ordering::Greater => right = mid,
        }
    }
    None
}

// Вправа 4 (★★). Дві "межі" у ВІДСОРТОВАНОМУ v (обидві - бінарним пошуком, O(log n)):
// lower_bound - перший індекс, де v[i] >= x;
// upper_bound - перший індекс, де v[i] > x.
// Якщо такого елемента немає - повертай v.len(). Підказка: шукай у напіввідкритому
// [left, right), де спочатку right = v.len(). (partition_point - для перевірки себе.)
fn lower_bound(v: &[i32], x: i32) -> usize {
    let (mut left, mut right) = (0, v.len());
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

fn upper_bound(v: &[i32], x: i32) -> usize {
    let (mut left, mut right) = (0, v.len());
    while left < right {
        let mid = left + (right - left) / 2;
        if v[mid] <= x {
            left = mid + 1;
        } else {
            right = mid;
        }
    }
    left
}

// Вправа 5 (★★). Скільки міток часу у ВІДСОРТОВАНОМУ times потрапляє в [from, to]?
// Використай свої lower_bound(from) і upper_bound(to): різниця індексів = кількість.
// Для from > to повертай 0 (і не забудь: різниця usize не може бути від'ємною).
fn count_in_window(times: &[i32], from: i32, to: i32) -> usize {
    if from > to {
        return 0;
    }
    upper_bound(times, to) - lower_bound(times, from)
}

// Вправа 6 (★★★). Порядок зльоту дронів: спершу з БІЛЬШИМ зарядом,
// а за однакового заряду - з меншим id. Напиши функцію порівняння cmp_takeoff
// (поверни Ordering) і відсортуй нею в sort_for_takeoff через sort_by.
// Підказка: b.battery.cmp(&a.battery).then(a.id.cmp(&b.id)).
#[derive(Debug, Clone, Copy)]
struct Drone {
    id: u32,
    battery: u8, // %
}

fn cmp_takeoff(a: &Drone, b: &Drone) -> Ordering {
    b.battery.cmp(&a.battery).then(a.id.cmp(&b.id))
}

fn sort_for_takeoff(drones: &mut [Drone]) {
    drones.sort_by(cmp_takeoff);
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

    let mut a = [5, 1, 4, 2, 8];
    let swaps = bubble_sort(&mut a);
    check(a == [1, 2, 4, 5, 8], "1: бульбашка сортує");
    check(swaps == 4, "1: рівно 4 обміни для [5,1,4,2,8]");
    check(bubble_sort(&mut [1, 2, 3]) == 0, "1: відсортований -> 0 обмінів");
    check(bubble_sort(&mut []) == 0, "1: порожній зріз не ламається");

    let mut b = [9, -3, 7, 7, 0, 12, -3];
    insertion_sort(&mut b);
    check(
        b == [-3, -3, 0, 7, 7, 9, 12],
        "2: вставки з повторами і від'ємними",
    );
    let mut one = [42];
    insertion_sort(&mut one);
    check(one == [42], "2: один елемент");
    insertion_sort(&mut []);

    let t = [2, 4, 8, 16, 32, 64, 128];
    check(binary_search(&t, 2) == Some(0), "3: перший елемент");
    check(binary_search(&t, 128) == Some(6), "3: останній елемент");
    check(binary_search(&t, 16) == Some(3), "3: середина");
    check(
        binary_search(&t, 5).is_none() && binary_search(&t, 1).is_none(),
        "3: немає -> None",
    );
    check(binary_search(&[], 5).is_none(), "3: порожній -> None");

    let times = [0, 10, 20, 20, 30, 40, 50];
    check(
        lower_bound(&times, 20) == 2 && upper_bound(&times, 20) == 4,
        "4: для 20: lower=2, upper=4",
    );
    check(
        lower_bound(&times, 15) == 2 && upper_bound(&times, 15) == 2,
        "4: для 15 (немає): обидва = 2",
    );
    check(
        lower_bound(&times, -5) == 0 && upper_bound(&times, 99) == 7,
        "4: краї: 0 і len()",
    );
    check(
        lower_bound(&[], 1) == 0 && upper_bound(&[], 1) == 0,
        "4: порожній -> 0",
    );

    check(count_in_window(&times, 15, 35) == 3, "5: [15, 35] -> 20, 20, 30");
    check(count_in_window(&times, 20, 20) == 2, "5: межі включно, повтори");
    check(count_in_window(&times, 60, 99) == 0, "5: правіше за всі -> 0");
    check(count_in_window(&times, 40, 10) == 0, "5: from > to -> 0");

    let d1 = Drone { id: 1, battery: 70 };
    let d2 = Drone { id: 2, battery: 95 };
    let d3 = Drone { id: 3, battery: 70 };
    check(
        cmp_takeoff(&d2, &d1) == Ordering::Less && cmp_takeoff(&d1, &d2) == Ordering::Greater,
        "6: більший заряд - раніше",
    );
    check(
        cmp_takeoff(&d1, &d3) == Ordering::Less && cmp_takeoff(&d1, &d1) == Ordering::Equal,
        "6: рівний заряд - менший id раніше",
    );
    let mut d = [
        d1,
        d2,
        d3,
        Drone { id: 4, battery: 100 },
        Drone { id: 5, battery: 95 },
    ];
    sort_for_takeoff(&mut d);
    let ids: Vec<u32> = d.iter().map(|x| x.id).collect();
    check(ids == [4, 2, 5, 1, 3], "6: порядок 4, 2, 5, 1, 3");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

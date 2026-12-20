// Урок 10. Розв'язки вправ: володіння, позичання, час життя, Drop, пул без купи.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises

use std::sync::atomic::{AtomicU32, Ordering};

// Вправа 1 (★): сумарна довжина (у байтах) усіх позивних.
// Функція лише ДИВИТЬСЯ на дані - тому приймає зріз позичених String.
fn total_len(names: &[String]) -> usize {
    names.iter().map(String::len).sum()
}

// Вправа 2 (★): створити НОВИЙ рядок "<base>-<n>": make_callsign("SKY", 7) == "SKY-7".
// Результат - String, яким володіє викликач (повертати &str на локальний рядок не можна!).
fn make_callsign(base: &str, n: u32) -> String {
    format!("{base}-{n}")
}

// Вправа 3 (★★): додати показання в журнал, але не більше max записів.
// Влізло - true, журнал повний - false (журнал не змінюється).
fn append_limited(log: &mut Vec<u16>, value: u16, max: usize) -> bool {
    if log.len() >= max {
        return false;
    }
    log.push(value);
    true
}

// Вправа 4 (★★): перше слово рядка (до першого пробілу) - як зріз ВСЕРЕДИНУ text.
// first_word("GPS lost now") == "GPS", first_word("RTL") == "RTL", first_word("") == "".
// Зверни увагу: компілятор сам вивів, що результат живе стільки ж, скільки text.
fn first_word(text: &str) -> &str {
    text.split(' ').next().unwrap_or("")
}

// Вправа 5 (★★): довший із двох рядків. Явний параметр часу життя 'a каже:
// "результат посилається на a або на b, тож живе не довше за обидва".
// Якщо довжини рівні - поверни a.
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

// Вправа 6 (★★): прибрати з журналу всі від'ємні показання НА МІСЦІ, зберігши порядок.
// Напиши циклом з індексом і v.remove(i) (або подумай, як зробити за один прохід).
// (Метод v.retain(|x| *x >= 0) робить це одним рядком - про такі |x| ... в уроці 15.)
fn remove_negative(v: &mut Vec<i32>) {
    // Один прохід: w - куди писати наступне невід'ємне значення
    let mut w = 0;
    for r in 0..v.len() {
        if v[r] >= 0 {
            v[w] = v[r];
            w += 1;
        }
    }
    v.truncate(w);
}

// Вправа 7 (★★★): RAII-охоронець. Поки ArmGuard існує - мотори "заармлені".
// Коли він зникає (кінець блоку, drop, паніка) - мотори мають бути роззброєні.
// ARMED - глобальний прапорець "скільки охоронців зараз живі".
// new: збільш ARMED на 1. Drop::drop: зменш на 1.
static ARMED: AtomicU32 = AtomicU32::new(0);

struct ArmGuard;

impl ArmGuard {
    fn new() -> Self {
        ARMED.fetch_add(1, Ordering::Relaxed);
        ArmGuard
    }
}

impl Drop for ArmGuard {
    fn drop(&mut self) {
        ARMED.fetch_sub(1, Ordering::Relaxed);
    }
}

fn armed_count() -> u32 {
    ARMED.load(Ordering::Relaxed)
}

// Вправа 8 (★★★): пул буферів пакетів БЕЗ купи - як у прошивці.
// 4 слоти по 8 байтів. alloc - знайти вільний слот, позначити зайнятим, повернути
// його номер (Some(i)); вільних немає - None. free(i) - звільнити слот.
// get_mut(i) - доступ до байтів зайнятого слота (None, якщо слот вільний або i поза межами).
const SLOTS: usize = 4;

struct PacketPool {
    data: [[u8; 8]; SLOTS],
    used: [bool; SLOTS],
}

impl PacketPool {
    fn new() -> Self {
        Self { data: [[0; 8]; SLOTS], used: [false; SLOTS] }
    }

    fn alloc(&mut self) -> Option<usize> {
        let i = self.used.iter().position(|&used| !used)?;
        self.used[i] = true;
        Some(i)
    }

    fn free(&mut self, i: usize) {
        if let Some(used) = self.used.get_mut(i) {
            *used = false;
        }
    }

    fn get_mut(&mut self, i: usize) -> Option<&mut [u8; 8]> {
        if *self.used.get(i)? {
            Some(&mut self.data[i])
        } else {
            None
        }
    }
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

    let names = vec![String::from("SKY-1"), String::from("HAWK"), String::new()];
    check(total_len(&names) == 9, "total_len([SKY-1, HAWK, \"\"]) == 9");
    check(names.len() == 3, "names усе ще наш після total_len (лише позичали)");

    check(make_callsign("SKY", 7) == "SKY-7", "make_callsign(SKY, 7) == SKY-7");
    check(make_callsign("", 0) == "-0", "make_callsign(\"\", 0) == -0");

    let mut log = vec![1, 2];
    check(append_limited(&mut log, 3, 3) && log == [1, 2, 3], "append_limited до 3 -> [1, 2, 3]");
    check(!append_limited(&mut log, 4, 3) && log == [1, 2, 3], "append_limited у повний -> false");

    check(first_word("GPS lost now") == "GPS", "first_word(\"GPS lost now\") == GPS");
    check(first_word("RTL") == "RTL", "first_word(\"RTL\") == RTL");
    check(first_word("").is_empty(), "first_word(\"\") == \"\"");

    check(longest("LOITER", "RTL") == "LOITER", "longest(LOITER, RTL) == LOITER");
    check(longest("AB", "CD") == "AB", "longest(AB, CD) == AB (рівні - перший)");

    let mut v = vec![5, -1, -2, 7, -3, 0, 9];
    remove_negative(&mut v);
    check(v == [5, 7, 0, 9], "remove_negative -> [5, 7, 0, 9]");
    let mut all_neg = vec![-1, -1];
    remove_negative(&mut all_neg);
    check(all_neg.is_empty(), "remove_negative([-1, -1]) -> []");

    check(armed_count() == 0, "на старті роззброєно");
    {
        let _g1 = ArmGuard::new();
        check(armed_count() == 1, "ArmGuard::new() -> заармлено 1");
        {
            let _g2 = ArmGuard::new();
            check(armed_count() == 2, "вкладений охоронець -> 2");
        }
        check(armed_count() == 1, "після блоку -> 1 (Drop спрацював)");
    }
    check(armed_count() == 0, "після зовнішнього блоку -> 0");
    let g = ArmGuard::new();
    drop(g);
    check(armed_count() == 0, "drop(g) -> 0");

    let mut pool = PacketPool::new();
    let a = pool.alloc();
    let b = pool.alloc();
    check(a == Some(0) && b == Some(1), "alloc, alloc -> Some(0), Some(1)");
    if let Some(buf) = pool.get_mut(0) {
        buf[0] = 0xFE; // маркер пакета MAVLink v1
    }
    check(pool.data[0][0] == 0xFE, "get_mut(0) дає доступ до байтів");
    check(pool.get_mut(2).is_none(), "get_mut(вільний слот) == None");
    check(pool.get_mut(17).is_none(), "get_mut(17) == None (поза межами, без паніки)");
    pool.alloc();
    pool.alloc();
    check(pool.alloc().is_none(), "п'ятий alloc -> None (пул вичерпано)");
    pool.free(1);
    check(pool.alloc() == Some(1), "free(1), alloc -> Some(1)");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

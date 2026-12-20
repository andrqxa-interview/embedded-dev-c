// Урок 5. Розв'язки вправ: хеш-таблиця, підрахунки, відсортований масив.
// Збірка: rustc --edition 2024 lesson05_exercises.rs && ./lesson05_exercises

const NAME_LEN: usize = 16; // до 16 байтів
const PARAM_CAP: usize = 8; // навмисно мала таблиця, щоб були колізії

// Ім'я фіксованого розміру (готове, як у прикладі)
#[derive(Clone, Copy)]
struct Name {
    bytes: [u8; NAME_LEN],
    len: usize,
}

impl Name {
    fn new(s: &str) -> Option<Name> {
        if s.len() > NAME_LEN {
            return None;
        }
        let mut bytes = [0; NAME_LEN];
        bytes[..s.len()].copy_from_slice(s.as_bytes());
        Some(Name { bytes, len: s.len() })
    }

    fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len]).unwrap_or("?")
    }
}

#[derive(Clone, Copy)]
struct Slot {
    name: Name,
    value: f32,
}

struct ParamTable {
    slots: [Option<Slot>; PARAM_CAP], // None - вільна комірка
    count: usize,
}

// Вправа 1 (★). Хеш FNV-1a (32 біти).
// h = 2166136261; для кожного байта рядка (s.bytes()): h = h XOR байт; h = h * 16777619.
// Множення переповнює u32 - так і треба, але звичайне * у debug-збірці панікує.
// Підказка: h.wrapping_mul(16777619).
fn hash_fnv1a(s: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in s.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    h
}

impl ParamTable {
    fn new() -> Self {
        ParamTable {
            slots: [None; PARAM_CAP],
            count: 0,
        }
    }

    // Вправа 2 (★★). Пошук комірки з лінійним зондуванням.
    // Почни з i = hash_fnv1a(name) as usize % PARAM_CAP. Поки не переглянув усі PARAM_CAP комірок:
    //   - комірка вільна (None)             -> Some(i) (тут імені точно немає, сюди можна писати);
    //   - у комірці саме це ім'я            -> Some(i);
    //   - інакше i = (i + 1) % PARAM_CAP.
    // Якщо обійшов усю таблицю - None (повна, імені немає).
    fn find_slot(&self, name: &str) -> Option<usize> {
        let mut i = hash_fnv1a(name) as usize % PARAM_CAP;
        for _ in 0..PARAM_CAP {
            match &self.slots[i] {
                None => return Some(i),
                Some(s) if s.name.as_str() == name => return Some(i),
                Some(_) => i = (i + 1) % PARAM_CAP,
            }
        }
        None
    }

    // Вправа 3 (★★). Запис і читання через find_slot.
    // set: ім'я довше за NAME_LEN або повна таблиця -> false.
    //      Нове ім'я: slots[i] = Some(Slot { .. }), count += 1. Існуюче - лише нове value.
    // get: є -> Some(value); немає -> None, нічого не створювати.
    fn set(&mut self, name: &str, value: f32) -> bool {
        let Some(n) = Name::new(name) else { return false };
        let Some(i) = self.find_slot(name) else {
            return false;
        };
        match &mut self.slots[i] {
            Some(slot) => slot.value = value,
            empty => {
                *empty = Some(Slot { name: n, value });
                self.count += 1;
            }
        }
        true
    }

    fn get(&self, name: &str) -> Option<f32> {
        let i = self.find_slot(name)?;
        self.slots[i].map(|s| s.value)
    }
}

// Вправа 4 (★★). Найчастіший код помилки в лозі (коди 0..=255).
// Порахуй у масиві let mut counts = [0u32; 256] (код сам собі індекс), потім знайди максимум.
// Нічия - менший код. Порожній лог -> None.
fn most_frequent_code(codes: &[u8]) -> Option<u8> {
    if codes.is_empty() {
        return None;
    }
    let mut counts = [0u32; 256];
    for &c in codes {
        counts[c as usize] += 1;
    }
    let mut best = 0;
    for code in 1..256 {
        if counts[code] > counts[best] {
            best = code;
        }
    }
    Some(best as u8)
}

// Вправа 5 (★★★). Завантаж параметри з рядків формату "NAME=VALUE" у таблицю.
// Рядки без '=', з порожнім іменем, з неправильним числом або задовгим іменем пропускай.
// Якщо ім'я повторюється - перемагає останнє. Поверни кількість УСПІШНО записаних рядків.
// Підказки: line.split_once('=') -> Some((name, value)) або None;
// value.parse::<f32>() -> Result; let Some(..) = .. else { continue };
fn load_params(t: &mut ParamTable, lines: &[&str]) -> usize {
    let mut ok = 0;
    for line in lines {
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let Ok(v) = value.parse::<f32>() else { continue };
        if !name.is_empty() && t.set(name, v) {
            ok += 1;
        }
    }
    ok
}

// Вправа 6 (★★). Значення за замовчуванням у ВІДСОРТОВАНОМУ за іменем масиві.
// Знайди name бінарним пошуком: DEFAULTS.binary_search_by(|d| d.0.cmp(name))
// або binary_search_by_key. Знайшли -> Some(value); ні -> None.
static DEFAULTS: [(&str, f32); 5] = [
    ("BATT_CAPACITY", 5000.0),
    ("BATT_LOW_VOLT", 10.5),
    ("FENCE_ENABLE", 0.0),
    ("RTL_ALT", 1500.0),
    ("WPNAV_SPEED", 500.0),
];

fn find_default(name: &str) -> Option<f32> {
    DEFAULTS
        .binary_search_by_key(&name, |d| d.0)
        .ok()
        .map(|i| DEFAULTS[i].1)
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
    let near = |v: Option<f32>, want: f32| v.is_some_and(|x| (x - want).abs() < 1e-3);

    check(
        hash_fnv1a("") == 2166136261,
        "1: хеш порожнього рядка = 2166136261",
    );
    check(hash_fnv1a("a") == 0xE40C292C, "1: хеш \"a\" = 0xE40C292C");
    check(
        hash_fnv1a("RTL_ALT") == 2165278877,
        "1: хеш \"RTL_ALT\" = 2165278877",
    );

    let mut t = ParamTable::new();
    let home = hash_fnv1a("RTL_ALT") as usize % PARAM_CAP;
    let other = |s: &str| {
        Some(Slot {
            name: Name::new(s).unwrap(),
            value: 0.0,
        })
    };
    check(
        t.find_slot("RTL_ALT") == Some(home),
        "2: порожня таблиця -> домашня комірка",
    );
    t.slots[home] = other("OTHER");
    check(
        t.find_slot("RTL_ALT") == Some((home + 1) % PARAM_CAP),
        "2: колізія -> наступна комірка",
    );
    for (i, slot) in t.slots.iter_mut().enumerate() {
        *slot = other(&format!("P{i}"));
    }
    check(
        t.find_slot("RTL_ALT").is_none(),
        "2: повна таблиця, імені немає -> None",
    );
    check(
        t.find_slot("P5") == Some(5),
        "2: у повній таблиці існуюче ім'я знаходиться",
    );

    let mut p = ParamTable::new();
    check(
        p.set("RTL_ALT", 1500.0) && p.set("WPNAV_SPEED", 500.0) && p.count == 2,
        "3: два нові параметри",
    );
    check(near(p.get("RTL_ALT"), 1500.0), "3: читання RTL_ALT");
    check(
        p.set("RTL_ALT", 2000.0) && p.count == 2 && near(p.get("RTL_ALT"), 2000.0),
        "3: перезапис не додає запис",
    );
    check(
        p.get("RTL_ALTT").is_none() && p.count == 2,
        "3: одруківка -> None, нічого не створено",
    );
    check(
        !p.set("SEVENTEEN_CHARS_X", 1.0),
        "3: ім'я з 17 символів не влазить -> false",
    );
    let filled = (0..6).all(|i| p.set(&format!("X{i}"), i as f32));
    check(
        filled && p.count == 8 && !p.set("ONE_MORE", 1.0),
        "3: повна таблиця -> false",
    );
    check(near(p.get("X5"), 5.0), "3: усі 8 знаходяться після колізій");

    check(
        most_frequent_code(&[7, 3, 7, 7, 12, 3]) == Some(7),
        "4: найчастіший код 7",
    );
    check(
        most_frequent_code(&[200, 4, 200, 4]) == Some(4),
        "4: нічия -> менший код",
    );
    check(
        most_frequent_code(&[255]) == Some(255),
        "4: код 255 (край масиву)",
    );
    check(most_frequent_code(&[]).is_none(), "4: порожній лог -> None");

    let mut lp = ParamTable::new();
    let lines = [
        "RTL_ALT=1500",
        "garbage",
        "=5",
        "BATT_LOW_VOLT=10.5",
        "FENCE_ENABLE=yes",
        "RTL_ALT=2000",
        "A_VERY_LONG_PARAM_NAME=1",
    ];
    check(load_params(&mut lp, &lines) == 3, "5: три правильні рядки");
    check(lp.count == 2, "5: два різні імені");
    check(near(lp.get("RTL_ALT"), 2000.0), "5: повтор - перемагає останнє");
    check(near(lp.get("BATT_LOW_VOLT"), 10.5), "5: дробове значення");

    check(near(find_default("RTL_ALT"), 1500.0), "6: RTL_ALT = 1500");
    check(near(find_default("BATT_CAPACITY"), 5000.0), "6: перший елемент");
    check(near(find_default("WPNAV_SPEED"), 500.0), "6: останній елемент");
    check(find_default("ARMING_CHECK").is_none(), "6: немає -> None");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

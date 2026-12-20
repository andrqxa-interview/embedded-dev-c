// Урок 5. Словники: хеш-таблиця параметрів автопілота.
// Збірка: rustc --edition 2024 example.rs && ./example

const NAME_LEN: usize = 16; // ім'я параметра: до 16 байтів (завершального '\0' немає)
const PARAM_CAP: usize = 16; // кількість комірок таблиці

// Ім'я фіксованого розміру: байти + довжина. Без купи, як heapless::String<16>.
#[derive(Clone, Copy)]
struct Name {
    bytes: [u8; NAME_LEN],
    len: usize,
}

impl Name {
    // None - ім'я задовге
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

// Хеш FNV-1a (32 біти): перетворює рядок на число
fn hash_fnv1a(s: &str) -> u32 {
    let mut h: u32 = 2166136261; // стартове значення ("offset basis")
    for b in s.bytes() {
        h ^= b as u32; // змішали байт
        h = h.wrapping_mul(16777619); // помножили на "FNV prime", переповнення - навмисне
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

    // Індекс комірки з цим ім'ям або першої порожньої на шляху; None - таблиця повна.
    // Друге число - скільки комірок переглянули (для навчання).
    fn find_slot(&self, name: &str) -> (Option<usize>, usize) {
        let start = hash_fnv1a(name) as usize % PARAM_CAP;
        for k in 0..PARAM_CAP {
            let i = (start + k) % PARAM_CAP; // лінійне зондування: дивимось наступну
            match &self.slots[i] {
                None => return (Some(i), k + 1),
                Some(slot) if slot.name.as_str() == name => return (Some(i), k + 1),
                Some(_) => {}
            }
        }
        (None, PARAM_CAP)
    }

    // Додати або змінити. false - ім'я задовге або таблиця повна.
    fn set(&mut self, name: &str, value: f32) -> bool {
        let Some(n) = Name::new(name) else { return false };
        let Some(i) = self.find_slot(name).0 else {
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

    // Прочитати. None - такого параметра немає (і нічого не створюється!).
    fn get(&self, name: &str) -> Option<f32> {
        let i = self.find_slot(name).0?;
        self.slots[i].map(|slot| slot.value)
    }
}

// ---------- Альтернатива: відсортований масив + binary_search ----------
// Значення за замовчуванням. ВАЖЛИВО: відсортовано за іменем!
static DEFAULTS: [(&str, f32); 5] = [
    ("BATT_LOW_VOLT", 10.5),
    ("FENCE_ALT_MAX", 100.0),
    ("FENCE_ENABLE", 0.0),
    ("RTL_ALT", 1500.0),
    ("WPNAV_SPEED", 500.0),
];

fn main() {
    println!("=== Хеш-функція FNV-1a ===");
    for name in [
        "RTL_ALT",
        "WPNAV_SPEED",
        "BATT_LOW_VOLT",
        "FENCE_ALT_MAX",
        "RTL_ALTT",
    ] {
        let h = hash_fnv1a(name);
        println!(
            "  {name:<14} hash={h:>10}  % {PARAM_CAP} = {:>2}",
            h as usize % PARAM_CAP
        );
    }

    println!("\n=== Таблиця параметрів ===");
    let mut params = ParamTable::new();
    params.set("RTL_ALT", 1500.0);
    params.set("WPNAV_SPEED", 500.0);
    params.set("BATT_LOW_VOLT", 10.5);
    params.set("FENCE_ALT_MAX", 100.0);
    params.set("FENCE_ENABLE", 1.0);
    params.set("ARMING_CHECK", 1.0);
    println!("Записів: {} з {PARAM_CAP} комірок", params.count);
    for (i, slot) in params.slots.iter().enumerate() {
        if let Some(s) = slot {
            let probes = params.find_slot(s.name.as_str()).1;
            println!(
                "  [{i:>2}] {:<14} = {:>7.1}  (спроб пошуку: {probes})",
                s.name.as_str(),
                s.value
            );
        }
    }

    if let Some(v) = params.get("RTL_ALT") {
        println!("RTL_ALT = {v}");
    }
    params.set("RTL_ALT", 2000.0);
    println!(
        "RTL_ALT після зміни = {:?}, записів: {}",
        params.get("RTL_ALT"),
        params.count
    );
    if params.get("RTL_ALTT").is_none() {
        println!("RTL_ALTT (одруківка) - немає, записів так само: {}", params.count);
    }
    let long_ok = params.set("THIS_NAME_IS_TOO_LONG", 1.0);
    println!("Задовге ім'я прийнято? {}", if long_ok { "так" } else { "ні" });

    println!("\n=== Підрахунок повідомлень (значення = лічильник) ===");
    let stream = [
        "HEARTBEAT",
        "GPS_RAW",
        "ATTITUDE",
        "GPS_RAW",
        "ATTITUDE",
        "HEARTBEAT",
        "ATTITUDE",
        "GPS_RAW",
        "SYS_STATUS",
        "ATTITUDE",
    ];
    let mut counts = ParamTable::new();
    for msg in stream {
        let c = counts.get(msg).unwrap_or(0.0); // якщо немає - 0
        counts.set(msg, c + 1.0);
    }
    println!("Різних типів: {}", counts.count);
    for msg in ["ATTITUDE", "GPS_RAW", "HEARTBEAT", "SYS_STATUS"] {
        println!("  {msg}: {}", counts.get(msg).unwrap_or(0.0));
    }

    println!("\n=== Підрахунок кодів помилок: масив як \"ідеальний хеш\" ===");
    let errors: [u8; 6] = [7, 3, 7, 7, 12, 3];
    let mut err_count = [0u32; 256]; // код 0..255 - сам собі індекс
    for e in errors {
        err_count[e as usize] += 1;
    }
    println!(
        "  код 3: {}, код 7: {}, код 12: {}",
        err_count[3], err_count[7], err_count[12]
    );

    println!("\n=== Відсортований масив + binary_search ===");
    if let Ok(i) = DEFAULTS.binary_search_by(|d| d.0.cmp("FENCE_ENABLE")) {
        println!(
            "За замовчуванням {} = {:.1} (індекс {i})",
            DEFAULTS[i].0, DEFAULTS[i].1
        );
    }
    let found = DEFAULTS.binary_search_by_key(&"ARMING_CHECK", |d| d.0).is_ok();
    println!(
        "ARMING_CHECK у списку за замовчуванням: {}",
        if found { "є" } else { "немає" }
    );

    println!("\n=== Те саме з std: HashMap (у купі) ===");
    let mut map = std::collections::HashMap::new();
    map.insert("RTL_ALT", 1500.0);
    *map.entry("RTL_ALT").or_insert(0.0) += 500.0;
    println!(
        "HashMap: RTL_ALT = {:?}, RTL_ALTT = {:?}",
        map.get("RTL_ALT"),
        map.get("RTL_ALTT")
    );
}

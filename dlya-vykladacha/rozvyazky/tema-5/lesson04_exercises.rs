// Урок 4. Вправи: MAC-таблиця, тег 802.1Q, access- і trunk-порти.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises
// Розв'язок для викладача.

use std::collections::HashMap;

const MAC_TABLE_SIZE: usize = 16;
const BROADCAST: &str = "ff:ff:ff:ff:ff:ff";

// Вправа 1 (★). MAC-таблиця без VLAN: learn запам'ятовує, за яким портом живе mac
// (новий порт перезаписує старий - пристрій переїхав; таблиця повна (MAC_TABLE_SIZE) - новий
// MAC не додається), lookup повертає порт або None.
struct MacTable {
    ports: HashMap<String, u32>,
}

impl MacTable {
    fn new() -> Self {
        MacTable {
            ports: HashMap::new(),
        }
    }

    fn learn(&mut self, mac: &str, port: u32) {
        if let Some(p) = self.ports.get_mut(mac) {
            *p = port;
        } else if self.ports.len() < MAC_TABLE_SIZE {
            self.ports.insert(mac.to_string(), port);
        }
    }

    fn lookup(&self, mac: &str) -> Option<u32> {
        self.ports.get(mac).copied()
    }
}

// Вправа 2 (★★). Рішення комутатора (один VLAN). ports - порти за зростанням.
// Кадр прийшов на in_port. Спершу вивчи src. Далі: dst == BROADCAST або невідомий ->
// усі порти, крім in_port (у порядку зростання); відомий -> тільки його порт; якщо він == in_port ->
// нікуди (порожній Vec).
fn forward(table: &mut MacTable, ports: &[u32], in_port: u32, src: &str, dst: &str) -> Vec<u32> {
    table.learn(src, in_port);
    match table.lookup(dst) {
        Some(p) if dst != BROADCAST => {
            if p == in_port {
                vec![]
            } else {
                vec![p]
            }
        }
        _ => ports.iter().copied().filter(|&p| p != in_port).collect(),
    }
}

// Вправа 3 (★★). Тег 802.1Q стоїть після двох MAC (байти 12..16):
//   байти 12-13 = 0x81 0x00 (TPID), байти 14-15 = TCI: PCP (3 біти пріоритету) | DEI (1) | VID (12 біт).
// Тег є - Some(VlanTag). Ні (або кадр коротший за 16 байтів) - None.
#[derive(Debug, PartialEq)]
struct VlanTag {
    vid: u16,
    pcp: u8,
}

fn parse_vlan_tag(frame: &[u8]) -> Option<VlanTag> {
    let h = frame.get(12..16)?;
    if h[..2] != [0x81, 0x00] {
        return None;
    }
    let tci = u16::from_be_bytes([h[2], h[3]]);
    Some(VlanTag {
        vid: tci & 0x0FFF,
        pcp: (tci >> 13) as u8,
    })
}

// Вправа 4 (★★). Вставити тег 0x8100 + TCI після 12 байтів MAC-адрес і повернути новий кадр.
// vid 1..=4094, pcp 0..=7; невірні значення або кадр коротший за 14 байтів -> копія без змін.
// Підказка: Vec::with_capacity, extend_from_slice.
fn add_vlan_tag(frame: &[u8], vid: u16, pcp: u8) -> Vec<u8> {
    if !(1..=4094).contains(&vid) || pcp > 7 || frame.len() < 14 {
        return frame.to_vec();
    }
    let tci = u16::from(pcp) << 13 | vid;
    let mut out = Vec::with_capacity(frame.len() + 4);
    out.extend_from_slice(&frame[..12]);
    out.extend_from_slice(&[0x81, 0x00]);
    out.extend_from_slice(&tci.to_be_bytes());
    out.extend_from_slice(&frame[12..]);
    out
}

// Вправа 5 (★). Прибрати тег (4 байти з 12-го), якщо він є. Без тегу - копія без змін.
fn strip_vlan_tag(frame: &[u8]) -> Vec<u8> {
    if parse_vlan_tag(frame).is_none() {
        return frame.to_vec();
    }
    [&frame[..12], &frame[16..]].concat()
}

// Вправа 6 (★★★). Вихід кадру з порту комутатора. Кадр усередині комутатора належить VLAN vlan.
//   Access: пропускає лише свій vlan, кадр виходить БЕЗ тегу;
//   Trunk: пропускає VLAN зі списку allowed; native виходить без тегу, інші - з тегом (pcp = 0).
// Кадр не пропускається - None. frame на вході - без тегу.
enum PortConfig {
    Access { vlan: u16 },
    Trunk { allowed: Vec<u16>, native: u16 },
}

fn egress(port: &PortConfig, frame: &[u8], vlan: u16) -> Option<Vec<u8>> {
    match port {
        PortConfig::Access { vlan: v } if *v == vlan => Some(frame.to_vec()),
        PortConfig::Trunk { native, .. } if *native == vlan => Some(frame.to_vec()),
        PortConfig::Trunk { allowed, .. } if allowed.contains(&vlan) => {
            Some(add_vlan_tag(frame, vlan, 0))
        }
        _ => None,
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

    let mut t = MacTable::new();
    check(
        t.lookup("02:00:00:00:00:01").is_none(),
        "1: порожня таблиця -> None",
    );
    t.learn("02:00:00:00:00:01", 3);
    check(
        t.lookup("02:00:00:00:00:01") == Some(3),
        "1: вивчили порт 3",
    );
    t.learn("02:00:00:00:00:01", 5);
    check(
        t.lookup("02:00:00:00:00:01") == Some(5),
        "1: пристрій переїхав на порт 5",
    );
    let mut full = MacTable::new();
    for i in 0..20 {
        full.learn(&format!("02:00:00:00:00:{i:02x}"), 1);
    }
    check(
        full.lookup("02:00:00:00:00:13").is_none(),
        "1: таблиця повна - новий MAC не додано",
    );

    let mut sw = MacTable::new();
    let ports = [1, 2, 3, 4];
    check(
        forward(&mut sw, &ports, 1, "aa:00:00:00:00:01", "aa:00:00:00:00:02") == [2, 3, 4],
        "2: невідомий адресат -> усі, крім вхідного",
    );
    check(sw.lookup("aa:00:00:00:00:01") == Some(1), "2: src вивчено");
    check(
        forward(&mut sw, &ports, 2, "aa:00:00:00:00:02", "aa:00:00:00:00:01") == [1],
        "2: відомий адресат -> тільки його порт",
    );
    check(
        forward(&mut sw, &ports, 3, "aa:00:00:00:00:03", BROADCAST) == [1, 2, 4],
        "2: broadcast -> усі, крім вхідного",
    );
    check(
        forward(&mut sw, &ports, 1, "aa:00:00:00:00:05", "aa:00:00:00:00:01").is_empty()
            && sw.lookup("aa:00:00:00:00:05") == Some(1),
        "2: адресат за вхідним портом -> відкинути",
    );

    let plain = [
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x02, 0, 0, 0, 0, 0x01, 0x08, 0x06, 0xAB, 0xCD,
    ];
    #[rustfmt::skip]
    let tagged = [
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x02, 0, 0, 0, 0, 0x01,
        0x81, 0x00, 0xA0, 0x0A, // тег: PCP 5, VID 10
        0x08, 0x06, 0xAB, 0xCD,
    ];
    check(
        parse_vlan_tag(&tagged) == Some(VlanTag { vid: 10, pcp: 5 }),
        "3: тег VID 10, PCP 5",
    );
    check(parse_vlan_tag(&plain).is_none(), "3: кадр без тегу");
    check(
        parse_vlan_tag(&tagged[..14]).is_none(),
        "3: закороткий кадр",
    );
    let max_vid = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x81, 0x00, 0x1F, 0xFE];
    check(
        parse_vlan_tag(&max_vid) == Some(VlanTag { vid: 4094, pcp: 0 }),
        "3: VID 4094 (DEI-біт не плутати з VID)",
    );

    check(
        add_vlan_tag(&plain, 10, 5) == tagged,
        "4: додали тег VID 10, PCP 5",
    );
    check(
        add_vlan_tag(&plain, 4095, 0) == plain && add_vlan_tag(&plain, 0, 0) == plain,
        "4: VID 0 і 4095 недопустимі",
    );
    check(
        add_vlan_tag(&plain, 10, 8) == plain,
        "4: PCP 8 недопустимий",
    );
    check(
        add_vlan_tag(&plain[..10], 10, 0) == plain[..10],
        "4: закороткий кадр - без змін",
    );

    check(strip_vlan_tag(&tagged) == plain, "5: тег прибрано");
    check(strip_vlan_tag(&plain) == plain, "5: без тегу - без змін");

    let access = PortConfig::Access { vlan: 10 };
    let trunk = PortConfig::Trunk {
        allowed: vec![10, 20],
        native: 10,
    };
    check(
        egress(&access, &plain, 10).as_deref() == Some(&plain[..]),
        "6: access VLAN 10 - кадр без тегу",
    );
    check(
        egress(&access, &plain, 20).is_none(),
        "6: access VLAN 10 не пропускає VLAN 20",
    );
    let out = egress(&trunk, &plain, 20).unwrap_or_default();
    check(
        parse_vlan_tag(&out) == Some(VlanTag { vid: 20, pcp: 0 }),
        "6: trunk - VLAN 20 з тегом",
    );
    check(
        egress(&trunk, &plain, 10).as_deref() == Some(&plain[..]),
        "6: trunk - native VLAN 10 без тегу",
    );
    check(
        egress(&trunk, &plain, 30).is_none(),
        "6: trunk не пропускає VLAN 30",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

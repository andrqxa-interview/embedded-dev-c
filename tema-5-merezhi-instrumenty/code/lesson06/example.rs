// Урок 6. Читаємо файл .pcap без бібліотек: глобальний заголовок, записи пакетів,
// дістаємо TCP-дані і рахуємо MAVLink-повідомлення за msgid.
// Збірка: rustc --edition 2024 example.rs && ./example sitl_mavlink.pcap
use std::collections::BTreeMap;
use std::process::ExitCode;

// Заголовки pcap записані в порядку байтів машини, що знімала (майже завжди little-endian).
fn u32le(b: &[u8], pos: usize) -> u32 {
    u32::from_le_bytes([b[pos], b[pos + 1], b[pos + 2], b[pos + 3]])
}

fn u16le(b: &[u8], pos: usize) -> u16 {
    u16::from_le_bytes([b[pos], b[pos + 1]])
}

// А всередині пакета - мережевий порядок (big-endian).
fn u16be(b: &[u8], pos: usize) -> u16 {
    u16::from_be_bytes([b[pos], b[pos + 1]])
}

fn msg_name(id: u32) -> &'static str {
    match id {
        0 => "HEARTBEAT",
        1 => "SYS_STATUS",
        33 => "GLOBAL_POSITION_INT",
        _ => "?",
    }
}

fn main() -> ExitCode {
    let path = std::env::args()
        .nth(1)
        .unwrap_or("sitl_mavlink.pcap".to_string());
    // Увесь файл у пам'ять одним викликом: Vec<u8> сам виділяє і звільняє пам'ять.
    let data = match std::fs::read(&path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Не можу відкрити {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    // Глобальний заголовок: 24 байти
    if data.len() < 24 || u32le(&data, 0) != 0xa1b2c3d4 {
        eprintln!("Це не pcap (або не little-endian / не мікросекундний формат)");
        return ExitCode::FAILURE;
    }
    println!("Файл: {path}, {} байтів", data.len());
    let linktype = u32le(&data, 20);
    println!(
        "Версія {}.{}, snaplen {}, linktype {linktype} (1 = Ethernet, 0 = loopback macOS)",
        u16le(&data, 4),
        u16le(&data, 6),
        u32le(&data, 16)
    );
    // Заголовок L2: Ethernet - 14 байтів, loopback macOS (NULL) - 4 байти (номер сімейства, 2 = IPv4)
    let l2 = match linktype {
        1 => 14,
        0 => 4,
        _ => {
            eprintln!(
                "Цей linktype приклад не розбирає. Знімай з -i lo (Linux) або -i lo0 (macOS)"
            );
            return ExitCode::FAILURE;
        }
    };

    let mut pos = 24;
    let mut packets = 0;
    let mut bytes = 0;
    let (mut first_sec, mut last_sec) = (0, 0);
    let mut with_data = 0;
    let mut counts: BTreeMap<u32, usize> = BTreeMap::new(); // msgid -> скільки; ключі завжди впорядковані

    while pos + 16 <= data.len() {
        // Заголовок запису: 16 байтів - секунди, мікросекунди, збережено байтів, було байтів
        let sec = u32le(&data, pos);
        let incl_len = u32le(&data, pos + 8) as usize;
        pos += 16;
        let Some(pkt) = data.get(pos..pos + incl_len) else {
            eprintln!("Обрізаний запис наприкінці файлу");
            break;
        };
        pos += incl_len;
        if packets == 0 {
            first_sec = sec;
        }
        last_sec = sec;
        packets += 1;
        bytes += incl_len;

        // L2 -> IPv4 (IHL) -> TCP (data offset) -> дані. Спершу довжина, потім індекси.
        if pkt.len() <= l2 + 20 {
            continue;
        }
        let is_ipv4 = if linktype == 1 {
            u16be(pkt, 12) == 0x0800
        } else {
            u32le(pkt, 0) == 2
        };
        if !is_ipv4 || pkt[l2 + 9] != 6 {
            continue;
        }
        let ip = l2;
        let tcp = ip + usize::from(pkt[ip] & 0x0F) * 4;
        let payload = tcp + usize::from(pkt[tcp + 12] >> 4) * 4;
        let end = ip + usize::from(u16be(pkt, ip + 2));
        if payload >= end {
            continue;
        }
        with_data += 1;
        // MAVLink 2: 0xFD, len, incompat, compat, seq, sysid, compid, msgid (3 байти LE)
        if pkt[payload] == 0xFD && payload + 10 <= end {
            let id = u32::from_le_bytes([pkt[payload + 7], pkt[payload + 8], pkt[payload + 9], 0]);
            *counts.entry(id).or_insert(0) += 1;
        }
    }

    println!(
        "Пакетів: {packets}, байтів у пакетах: {bytes}, тривалість ~{} с",
        last_sec - first_sec
    );
    println!("З даними (не порожні ACK): {with_data}");
    println!("MAVLink 2 за msgid (перше повідомлення в кожному пакеті):");
    for (id, n) in &counts {
        println!("  {id} {}: {n}", msg_name(*id));
    }
    ExitCode::SUCCESS
}

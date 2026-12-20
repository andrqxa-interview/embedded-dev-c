// Урок 6. Вправи: формат pcap і пошук MAVLink-повідомлень у потоці байтів.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises
// Запускай з папки code/lesson06 - вправа 6 читає файл sitl_mavlink.pcap (або передай шлях аргументом).
// Розв'язок для викладача.

// Вправа 1 (★). Прочитати 32-бітне число little-endian з b[pos..pos + 4].
// Зроби зсувами (b[pos] | b[pos + 1] << 8 ...); u32::from_le_bytes - для перевірки себе.
fn read_u32le(b: &[u8], pos: usize) -> u32 {
    u32::from(b[pos])
        | u32::from(b[pos + 1]) << 8
        | u32::from(b[pos + 2]) << 16
        | u32::from(b[pos + 3]) << 24
}

// Вправа 2 (★★). Глобальний заголовок pcap (24 байти, little-endian):
//   0  magic (0xa1b2c3d4 - час у мікросекундах, 0xa1b23c4d - у наносекундах)
//   4  version_major (2 Б), 6 version_minor (2 Б), 8 thiszone (4), 12 sigfigs (4)
//   16 snaplen (4) - максимум байтів пакета, що зберігається
//   20 linktype (4) - 1 Ethernet, 0 "NULL" (loopback на macOS), 113 "Linux cooked" (tcpdump -i any)
// None, якщо менше 24 байтів або magic невідомий.
#[derive(Debug, PartialEq)]
struct PcapHeader {
    nanoseconds: bool,
    version_major: u16,
    version_minor: u16,
    snaplen: u32,
    linktype: u32,
}

fn parse_global_header(file: &[u8]) -> Option<PcapHeader> {
    if file.len() < 24 {
        return None;
    }
    let nanoseconds = match read_u32le(file, 0) {
        0xa1b2c3d4 => false,
        0xa1b23c4d => true,
        _ => return None,
    };
    Some(PcapHeader {
        nanoseconds,
        version_major: u16::from_le_bytes([file[4], file[5]]),
        version_minor: u16::from_le_bytes([file[6], file[7]]),
        snaplen: read_u32le(file, 16),
        linktype: read_u32le(file, 20),
    })
}

// Вправа 3 (★★). Записи пакетів після глобального заголовка: 16 байтів заголовка
// (ts_sec, ts_usec, incl_len, orig_len - по 4 Б LE) + incl_len байтів даних.
// Повернути всі ЦІЛІ записи і прапорець "файл цілий".
// data у Packet - зріз усередині file (нічого не копіюємо), його довжина - incl_len.
// Останній запис обрізаний - не додавати його, прапорець false. Файл без глобального заголовка -
// (порожньо, false).
struct Packet<'a> {
    ts_sec: u32,
    ts_usec: u32,
    orig_len: u32,
    data: &'a [u8],
}

fn read_packets(file: &[u8]) -> (Vec<Packet<'_>>, bool) {
    if parse_global_header(file).is_none() {
        return (Vec::new(), false);
    }
    let mut packets = Vec::new();
    let mut pos = 24;
    while pos < file.len() {
        if pos + 16 > file.len() {
            return (packets, false);
        }
        let incl_len = read_u32le(file, pos + 8) as usize;
        let Some(data) = file.get(pos + 16..pos + 16 + incl_len) else {
            return (packets, false);
        };
        packets.push(Packet {
            ts_sec: read_u32le(file, pos),
            ts_usec: read_u32le(file, pos + 4),
            orig_len: read_u32le(file, pos + 12),
            data,
        });
        pos += 16 + incl_len;
    }
    (packets, true)
}

// Вправа 4 (★). Сума розмірів даних усіх пакетів.
fn total_bytes(packets: &[Packet]) -> usize {
    packets.iter().map(|p| p.data.len()).sum()
}

// Вправа 5 (★★★). Знайти всі MAVLink-повідомлення в потоці байтів (дані TCP) і повернути їхні msgid.
//   MAVLink 2: 0xFD, len, incompat_flags, compat_flags, seq, sysid, compid, msgid (3 Б LE), дані(len), CRC(2)
//              усього 12 + len; якщо incompat_flags & 0x01 - є підпис ще +13 байтів.
//   MAVLink 1: 0xFE, len, seq, sysid, compid, msgid (1 Б), дані(len), CRC(2) - усього 8 + len.
// Ідемо по байтах: на 0xFD/0xFE, якщо повідомлення вміщається повністю, - записати msgid і
// перестрибнути через нього; якщо не вміщається - зупинитись (чекати наступних байтів).
// Інші байти - пропускати (сміття між повідомленнями). CRC тут не перевіряємо.
fn find_mavlink(stream: &[u8]) -> Vec<u32> {
    let mut ids = Vec::new();
    let mut i = 0;
    while i < stream.len() {
        let rest = &stream[i..];
        let (total, id) = match rest[0] {
            0xFD if rest.len() >= 10 => {
                let signed = if rest[2] & 0x01 != 0 { 13 } else { 0 };
                (
                    12 + usize::from(rest[1]) + signed,
                    u32::from_le_bytes([rest[7], rest[8], rest[9], 0]),
                )
            }
            0xFE if rest.len() >= 6 => (8 + usize::from(rest[1]), u32::from(rest[5])),
            0xFD | 0xFE => break, // заголовок ще не прийшов повністю
            _ => {
                i += 1;
                continue;
            }
        };
        if total > rest.len() {
            break;
        }
        ids.push(id);
        i += total;
    }
    ids
}

// Вправа 6 (★). Прочитати весь файл у пам'ять. Не вдалося відкрити - None.
// У C це fopen + fseek/ftell + malloc + fread + free. У Rust - один виклик std::fs::read
// (повертає Result; .ok() перетворить його в Option). Пам'ять звільниться сама.
fn load_file(path: &str) -> Option<Vec<u8>> {
    std::fs::read(path).ok()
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

    let le = [0x78, 0x56, 0x34, 0x12, 0xd4, 0xc3, 0xb2, 0xa1];
    check(
        read_u32le(&le, 0) == 0x12345678,
        "1: 78 56 34 12 -> 0x12345678",
    );
    check(
        read_u32le(&le, 4) == 0xa1b2c3d4,
        "1: d4 c3 b2 a1 -> 0xa1b2c3d4 (magic pcap)",
    );

    let hdr: [u8; 24] = [
        0xd4, 0xc3, 0xb2, 0xa1, 2, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 1, 0, 0, 0,
    ];
    let h = parse_global_header(&hdr);
    check(
        h.as_ref()
            .is_some_and(|h| h.version_major == 2 && h.version_minor == 4),
        "2: версія 2.4",
    );
    check(
        h.is_some_and(|h| h.snaplen == 262144 && h.linktype == 1 && !h.nanoseconds),
        "2: snaplen 262144, Ethernet, мікросекунди",
    );
    let mut nano = hdr;
    nano[0] = 0x4d;
    nano[1] = 0x3c;
    check(
        parse_global_header(&nano).is_some_and(|h| h.nanoseconds),
        "2: наносекундний magic 0xa1b23c4d",
    );
    let mut bad = hdr;
    bad[0] = 0x00;
    check(
        parse_global_header(&bad).is_none() && parse_global_header(&hdr[..20]).is_none(),
        "2: невідомий magic і короткий файл - None",
    );

    let rec1 = [
        10, 0, 0, 0, 5, 0, 0, 0, 3, 0, 0, 0, 3, 0, 0, 0, 0xAA, 0xBB, 0xCC,
    ];
    let rec2 = [11, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 60, 0, 0, 0, 0x01, 0x02]; // обрізано snaplen-ом
    let file = [&hdr[..], &rec1, &rec2].concat();
    let (pk, whole) = read_packets(&file);
    check(whole && pk.len() == 2, "3: два записи");
    check(
        pk.first()
            .is_some_and(|p| p.ts_sec == 10 && p.ts_usec == 5 && p.data == [0xAA, 0xBB, 0xCC]),
        "3: перший - час 10.000005, 3 байти",
    );
    check(
        pk.get(1)
            .is_some_and(|p| p.data.len() == 2 && p.orig_len == 60),
        "3: другий - збережено 2 з 60",
    );
    let (pc, whole_c) = read_packets(&file[..file.len() - 1]);
    check(
        !whole_c && pc.len() == 1,
        "3: обрізаний останній запис - false, 1 цілий пакет",
    );
    let (none, whole_n) = read_packets(&hdr);
    check(
        whole_n && none.is_empty(),
        "3: тільки заголовок - 0 пакетів, true",
    );
    check(
        read_packets(&bad).0.is_empty() && !read_packets(&bad).1,
        "3: без заголовка - порожньо, false",
    );

    check(total_bytes(&pk) == 5, "4: 3 + 2 = 5 байтів");
    check(total_bytes(&[]) == 0, "4: немає пакетів -> 0");

    // HEARTBEAT від станції (MAVLink 2) + сміття + SYS_STATUS (MAVLink 1) + початок обрізаного повідомлення
    let hb2 = [
        0xFD, 0x09, 0x00, 0x00, 0x00, 0xFF, 0xBE, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06,
        0x08, 0x00, 0x00, 0x03, 0x5C, 0x2B,
    ];
    let v1 = [0xFE, 0x02, 0x07, 0x01, 0x01, 0x01, 0x11, 0x22, 0x33, 0x44];
    let cut_msg = [
        0xFD, 0x1C, 0x00, 0x00, 0x02, 0x01, 0x01, 0x21, 0x00, 0x00, 0xA6,
    ];
    let stream = [&hb2[..], &[0x42], &v1].concat(); // 0x42 - сміття
    check(find_mavlink(&hb2) == [0], "5: один HEARTBEAT (msgid 0)");
    check(
        find_mavlink(&stream) == [0, 1],
        "5: MAVLink 2 + сміття + MAVLink 1",
    );
    check(
        find_mavlink(&[&stream[..], &cut_msg].concat()) == [0, 1],
        "5: обрізане повідомлення не рахуємо",
    );
    check(
        find_mavlink(&stream[..3]).is_empty(),
        "5: обрізаний заголовок - нічого",
    );
    let mut signed = hb2;
    signed[2] = 0x01;
    let signed_stream = [&signed[..], &[0u8; 13], &hb2].concat();
    check(
        find_mavlink(&signed_stream) == [0, 0],
        "5: підписане повідомлення (+13 байтів)",
    );
    check(find_mavlink(&[]).is_empty(), "5: порожній потік");

    // Шлях з аргументу або sitl_mavlink.pcap поруч; запасні - з кореня репозиторію і з розв'язків.
    let arg = std::env::args().nth(1);
    let candidates = [
        "sitl_mavlink.pcap",
        "tema-5-merezhi-instrumenty/code/lesson06/sitl_mavlink.pcap",
        "../../../tema-5-merezhi-instrumenty/code/lesson06/sitl_mavlink.pcap",
    ];
    let real = match &arg {
        Some(path) => load_file(path),
        None => candidates.iter().find_map(|p| load_file(p)),
    };
    check(
        real.as_ref().is_some_and(|r| r.len() == 6180),
        "6: файл sitl_mavlink.pcap - 6180 байтів",
    );
    let (rp, rwhole) = read_packets(real.as_deref().unwrap_or(&[]));
    check(
        rwhole && rp.len() == 62 && total_bytes(&rp) == 5164,
        "6: 62 пакети, 5164 байти",
    );
    check(
        load_file("no_such_file.pcap").is_none(),
        "6: немає файлу -> None",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

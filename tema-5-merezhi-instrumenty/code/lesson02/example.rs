// Урок 2. Розбираємо справжній кадр по шарах: Ethernet -> IP -> TCP -> MAVLink.
// Кадр знято tcpdump-ом на інтерфейсі lo: "борт" (порт 5760, як SITL) шле наземній станції
// повідомлення GLOBAL_POSITION_INT. На lo MAC-адреси нульові - це нормально.
// Збірка: rustc --edition 2024 example.rs && ./example

const FRAME: [u8; 106] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00, 0x45, 0x00,
    0x00, 0x5C, 0x04, 0xA5, 0x40, 0x00, 0x40, 0x06, 0x37, 0xF5, 0x7F, 0x00, 0x00, 0x01, 0x7F, 0x00,
    0x00, 0x01, 0x16, 0x80, 0xAA, 0xFE, 0x55, 0x13, 0x7C, 0xA0, 0x0A, 0xBA, 0xCA, 0x47, 0x80, 0x18,
    0x00, 0x40, 0xFE, 0x50, 0x00, 0x00, 0x01, 0x01, 0x08, 0x0A, 0xF0, 0xE3, 0x26, 0xE0, 0x3E, 0xF0,
    0x4F, 0xE2, 0xFD, 0x1C, 0x00, 0x00, 0x02, 0x01, 0x01, 0x21, 0x00, 0x00, 0xA6, 0x18, 0xBC, 0x37,
    0x08, 0x13, 0x12, 0x1E, 0x50, 0x80, 0x31, 0x12, 0x00, 0x71, 0x02, 0x00, 0x10, 0x27, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x28, 0x23, 0x19, 0x2F,
];

// У мережі числа йдуть big-endian: старший байт першим ("мережевий порядок байтів").
fn be16(b: &[u8], pos: usize) -> u16 {
    u16::from_be_bytes([b[pos], b[pos + 1]])
}

fn mac(b: &[u8], pos: usize) -> String {
    let m = &b[pos..pos + 6];
    format!(
        "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
        m[0], m[1], m[2], m[3], m[4], m[5]
    )
}

fn ip(b: &[u8], pos: usize) -> std::net::Ipv4Addr {
    std::net::Ipv4Addr::new(b[pos], b[pos + 1], b[pos + 2], b[pos + 3])
}

fn main() {
    let frame = &FRAME[..];
    println!("Кадр: {} байтів\n", frame.len());

    // Шар 2: Ethernet - 14 байтів
    println!("[Ethernet] 14 Б");
    println!("  куди (dst MAC):   {}", mac(frame, 0));
    println!("  звідки (src MAC): {}", mac(frame, 6));
    println!(
        "  EtherType:        0x{:04X} (0x0800 = IPv4)",
        be16(frame, 12)
    );

    // Шар 3: IPv4 - довжина заголовка в полі IHL (у 4-байтових словах)
    let ip_start = 14;
    let version = frame[ip_start] >> 4;
    let ip_header_len = usize::from(frame[ip_start] & 0x0F) * 4;
    println!("[IPv4] {ip_header_len} Б");
    println!(
        "  версія {version}, загальна довжина {}, TTL {}, протокол {} (6 = TCP, 17 = UDP)",
        be16(frame, ip_start + 2),
        frame[ip_start + 8],
        frame[ip_start + 9]
    );
    println!(
        "  {} -> {}",
        ip(frame, ip_start + 12),
        ip(frame, ip_start + 16)
    );

    // Шар 4: TCP - довжина заголовка у старших 4 бітах байта 12
    let tcp_start = ip_start + ip_header_len;
    let tcp_header_len = usize::from(frame[tcp_start + 12] >> 4) * 4;
    let flags = frame[tcp_start + 13];
    let mut names = String::new();
    for (bit, name) in [
        (0x02, " SYN"),
        (0x10, " ACK"),
        (0x08, " PSH"),
        (0x01, " FIN"),
    ] {
        if flags & bit != 0 {
            names.push_str(name);
        }
    }
    println!("[TCP] {tcp_header_len} Б (20 + 12 опцій)");
    println!(
        "  порт {} -> порт {}, прапорці:{names}",
        be16(frame, tcp_start),
        be16(frame, tcp_start + 2)
    );

    // Шар 7: дані застосунку - MAVLink 2 (msgid - 3 байти little-endian)
    let data = &frame[tcp_start + tcp_header_len..];
    let msgid = u32::from_le_bytes([data[7], data[8], data[9], 0]);
    println!("[MAVLink] {} Б", data.len());
    println!(
        "  старт 0x{:02X} (MAVLink 2), довжина корисних даних {}, sysid {}, msgid {msgid} (GLOBAL_POSITION_INT)",
        data[0], data[1], data[5]
    );

    let headers = frame.len() - data.len();
    println!(
        "\nЗаголовки: {headers} байтів, корисні дані: {} байтів ({}% кадру)",
        data.len(),
        data.len() * 100 / frame.len()
    );
    println!(
        "Той самий пакет по UDP: {} Б замість {} Б",
        14 + 20 + 8 + data.len(),
        frame.len()
    );
}

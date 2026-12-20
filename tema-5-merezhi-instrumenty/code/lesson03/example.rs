// Урок 3. Підмережа "на пальцях": 192.168.10.37/26 у двійковому вигляді.
// Збірка: rustc --edition 2024 example.rs && ./example
use std::net::Ipv4Addr;

// IPv4-адреса - це просто 32-бітне число: 192.168.10.37 = (192 << 24) | (168 << 16) | (10 << 8) | 37
fn make_ip(a: u8, b: u8, c: u8, d: u8) -> u32 {
    u32::from(a) << 24 | u32::from(b) << 16 | u32::from(c) << 8 | u32::from(d)
}

// 32 біти групами по 8, через крапку.
fn to_binary(ip: u32) -> String {
    let b = ip.to_be_bytes();
    format!("{:08b}.{:08b}.{:08b}.{:08b}", b[0], b[1], b[2], b[3])
}

fn row(name: &str, ip: u32) {
    // Ipv4Addr::from(u32) друкується як "a.b.c.d"
    println!("{name} {}  {}", to_binary(ip), Ipv4Addr::from(ip));
}

fn main() {
    let ip = make_ip(192, 168, 10, 37);
    let prefix: u32 = 26;
    // маска: prefix одиниць зліва. Зсув u32 на 32 - переповнення (у debug - паніка),
    // тому checked_shl: None для зсуву >= 32, і тоді маска 0 (/0).
    let mask = u32::MAX.checked_shl(32 - prefix).unwrap_or(0);

    let network = ip & mask; // обнулити біти хоста
    let broadcast = network | !mask; // усі біти хоста = 1 (у Rust "не" для бітів - це !)
    let hosts = !mask - 1; // мінус адреса мережі і broadcast

    println!("Адреса 192.168.10.37/{prefix}\n");
    row("адреса     ", ip);
    row("маска      ", mask);
    row("мережа  (&)", network);
    row("broadcast  ", broadcast);

    println!(
        "\nДіапазон хостів: {} - {} ({hosts} адреси)\n",
        Ipv4Addr::from(network + 1),
        Ipv4Addr::from(broadcast - 1)
    );

    for other in [make_ip(192, 168, 10, 20), make_ip(192, 168, 10, 70)] {
        let same = other & mask == network;
        let verdict = if same {
            " — та сама мережа: шлемо напряму"
        } else {
            " — інша мережа: шлемо через шлюз"
        };
        println!("{}{verdict}", Ipv4Addr::from(other));
    }
}

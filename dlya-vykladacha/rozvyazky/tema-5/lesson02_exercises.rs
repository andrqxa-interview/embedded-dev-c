// Урок 2. Вправи: заголовки Ethernet, IPv4, TCP/UDP - розбираємо кадр байт за байтом.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises
// Розв'язок для викладача.

use std::net::Ipv4Addr;

// Вправа 1 (★). MAC-адреса з 6 байтів, починаючи з pos, у вигляді "aa:bb:cc:dd:ee:ff"
// (малі літери, завжди дві цифри). Якщо байтів не вистачає - None.
// Підказка: frame.get(pos..pos + 6) не панікує, а повертає Option; format!("{:02x}", b).
fn mac_to_string(frame: &[u8], pos: usize) -> Option<String> {
    let m = frame.get(pos..pos + 6)?;
    let parts: Vec<String> = m.iter().map(|b| format!("{b:02x}")).collect();
    Some(parts.join(":"))
}

// Вправа 2 (★). Чи це широкомовна (broadcast) MAC-адреса ff:ff:ff:ff:ff:ff (6 байтів з pos)?
fn is_broadcast_mac(frame: &[u8], pos: usize) -> bool {
    frame.get(pos..pos + 6) == Some(&[0xFF; 6][..])
}

// Вправа 3 (★). Назва EtherType: 0x0800 "IPv4", 0x0806 "ARP", 0x86DD "IPv6", 0x8100 "VLAN", інше "?".
fn ether_type_name(ether_type: u16) -> &'static str {
    match ether_type {
        0x0800 => "IPv4",
        0x0806 => "ARP",
        0x86DD => "IPv6",
        0x8100 => "VLAN",
        _ => "?",
    }
}

// Вправа 4 (★★). Розбір заголовка IPv4, що починається з байта pos.
// version - старші 4 біти першого байта; header_len - молодші 4 біти * 4 (у байтах);
// ttl - байт 8; protocol - байт 9; src - байти 12..16; dst - 16..20.
// Не вистачає 20 байтів - None.
#[derive(Debug, PartialEq)]
struct Ipv4Info {
    version: u8,
    header_len: usize,
    ttl: u8,
    protocol: u8,
    src: Ipv4Addr,
    dst: Ipv4Addr,
}

fn parse_ipv4(frame: &[u8], pos: usize) -> Option<Ipv4Info> {
    let h = frame.get(pos..pos + 20)?;
    Some(Ipv4Info {
        version: h[0] >> 4,
        header_len: usize::from(h[0] & 0x0F) * 4,
        ttl: h[8],
        protocol: h[9],
        src: Ipv4Addr::new(h[12], h[13], h[14], h[15]),
        dst: Ipv4Addr::new(h[16], h[17], h[18], h[19]),
    })
}

// Вправа 5 (★★). Розмір Ethernet-кадру (без 4 байтів FCS) для payload байтів даних застосунку:
// Ethernet 14 + IPv4 20 + (TCP 20 або UDP 8) + payload.
// Але: дані Ethernet (усе після 14 байтів заголовка) не можуть бути коротші за 46 байтів -
// коротші доповнюються нулями (padding). Тобто кадр не менший за 60 байтів.
fn frame_size(payload: usize, tcp: bool) -> usize {
    let l4 = if tcp { 20 } else { 8 };
    (14 + 20 + l4 + payload).max(60)
}

// Вправа 6 (★★★). Знайти дані застосунку в кадрі: Ethernet (14) -> IPv4 (довжина з IHL) ->
// TCP (довжина = старші 4 біти байта 12 заголовка TCP, * 4) або UDP (8).
// Кінець даних визначай за полем "загальна довжина" IPv4 (байти 2-3, big-endian), а не за
// розміром кадру: у короткому кадрі в кінці може бути padding.
// Успіх - зріз з даними (всередині frame, без копіювання).
// None, якщо EtherType не 0x0800, протокол не 6/17 або довжин не вистачає.
fn extract_payload(frame: &[u8]) -> Option<&[u8]> {
    let ether_type = u16::from_be_bytes([*frame.get(12)?, *frame.get(13)?]);
    if ether_type != 0x0800 {
        return None;
    }
    let ip = parse_ipv4(frame, 14)?;
    let total = usize::from(u16::from_be_bytes([frame[16], frame[17]]));
    let l4_start = 14 + ip.header_len;
    let l4_len = match ip.protocol {
        6 => usize::from(*frame.get(l4_start + 12)? >> 4) * 4,
        17 => 8,
        _ => return None,
    };
    frame.get(l4_start + l4_len..14 + total)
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

    // Справжній кадр з уроку (lo, TCP 5760 -> 43774, MAVLink GLOBAL_POSITION_INT)
    let tcp_frame: [u8; 106] = [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00, 0x45,
        0x00, 0x00, 0x5C, 0x04, 0xA5, 0x40, 0x00, 0x40, 0x06, 0x37, 0xF5, 0x7F, 0x00, 0x00, 0x01,
        0x7F, 0x00, 0x00, 0x01, 0x16, 0x80, 0xAA, 0xFE, 0x55, 0x13, 0x7C, 0xA0, 0x0A, 0xBA, 0xCA,
        0x47, 0x80, 0x18, 0x00, 0x40, 0xFE, 0x50, 0x00, 0x00, 0x01, 0x01, 0x08, 0x0A, 0xF0, 0xE3,
        0x26, 0xE0, 0x3E, 0xF0, 0x4F, 0xE2, 0xFD, 0x1C, 0x00, 0x00, 0x02, 0x01, 0x01, 0x21, 0x00,
        0x00, 0xA6, 0x18, 0xBC, 0x37, 0x08, 0x13, 0x12, 0x1E, 0x50, 0x80, 0x31, 0x12, 0x00, 0x71,
        0x02, 0x00, 0x10, 0x27, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x28, 0x23, 0x19,
        0x2F,
    ];
    // Короткий UDP-кадр: 192.168.1.10:14550 -> 192.168.1.255:14550, 4 байти даних, далі padding
    #[rustfmt::skip]
    let udp_frame: [u8; 60] = [
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x02, 0x42, 0xac, 0x11, 0x00, 0x0A, 0x08, 0x00, // Ethernet
        0x45, 0x00, 0x00, 0x20, 0x00, 0x01, 0x00, 0x00, 0x40, 0x11, 0x00, 0x00,             // IPv4 ...
        0xC0, 0xA8, 0x01, 0x0A, 0xC0, 0xA8, 0x01, 0xFF,                                     // ... адреси
        0x38, 0xD6, 0x38, 0xD6, 0x00, 0x0C, 0x00, 0x00,                                     // UDP
        0xDE, 0xAD, 0xBE, 0xEF,                                                             // дані
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // padding
    ];

    check(
        mac_to_string(&udp_frame, 6).as_deref() == Some("02:42:ac:11:00:0a"),
        "1: MAC відправника 02:42:ac:11:00:0a",
    );
    check(
        mac_to_string(&tcp_frame, 0).as_deref() == Some("00:00:00:00:00:00"),
        "1: нульовий MAC на lo",
    );
    check(
        mac_to_string(&udp_frame, 57).is_none(),
        "1: не вистачає байтів -> None",
    );

    check(
        is_broadcast_mac(&udp_frame, 0),
        "2: ff:ff:ff:ff:ff:ff - broadcast",
    );
    check(
        !is_broadcast_mac(&udp_frame, 6),
        "2: MAC відправника - не broadcast",
    );

    check(
        ether_type_name(0x0800) == "IPv4" && ether_type_name(0x0806) == "ARP",
        "3: IPv4 і ARP",
    );
    check(
        ether_type_name(0x8100) == "VLAN" && ether_type_name(0x86DD) == "IPv6",
        "3: VLAN і IPv6",
    );
    check(ether_type_name(0x1234) == "?", "3: невідомий -> ?");

    let t = parse_ipv4(&tcp_frame, 14);
    let lo = Ipv4Addr::new(127, 0, 0, 1);
    check(
        t.as_ref()
            .is_some_and(|t| t.version == 4 && t.header_len == 20),
        "4: версія 4, заголовок 20 байтів",
    );
    check(
        t.as_ref().is_some_and(|t| t.ttl == 64 && t.protocol == 6),
        "4: TTL 64, протокол 6 (TCP)",
    );
    check(
        t.as_ref().is_some_and(|t| t.src == lo && t.dst == lo),
        "4: 127.0.0.1 -> 127.0.0.1",
    );
    let u = parse_ipv4(&udp_frame, 14);
    check(
        u.is_some_and(|u| {
            u.protocol == 17
                && u.src == Ipv4Addr::new(192, 168, 1, 10)
                && u.dst == Ipv4Addr::new(192, 168, 1, 255)
        }),
        "4: UDP 192.168.1.10 -> .255",
    );
    check(
        parse_ipv4(&udp_frame[..30], 14).is_none(),
        "4: обрізаний заголовок -> None",
    );

    check(frame_size(40, true) == 94, "5: 40 Б MAVLink по TCP -> 94");
    check(frame_size(40, false) == 82, "5: 40 Б по UDP -> 82");
    check(
        frame_size(4, false) == 60,
        "5: 4 Б по UDP -> 60 (padding до мінімуму)",
    );
    check(
        frame_size(0, true) == 60,
        "5: порожній TCP-сегмент (ACK) -> 60",
    );

    check(
        extract_payload(&tcp_frame).is_some_and(|d| d.len() == 40 && d[0] == 0xFD && d[7] == 33),
        "6: з TCP-кадру - 40 Б MAVLink, msgid 33",
    );
    check(
        extract_payload(&udp_frame) == Some(&[0xDE, 0xAD, 0xBE, 0xEF][..]),
        "6: з UDP-кадру - рівно 4 Б, padding відкинуто",
    );
    let mut arp = udp_frame;
    arp[13] = 0x06;
    check(extract_payload(&arp).is_none(), "6: ARP-кадр -> None");
    check(
        extract_payload(&tcp_frame[..30]).is_none(),
        "6: обрізаний кадр -> None",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

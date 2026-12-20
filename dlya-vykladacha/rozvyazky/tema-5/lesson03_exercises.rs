// Урок 3. Вправи: калькулятор підмереж на бітових операціях (тема 2, урок 10).
// Збірка: rustc --edition 2024 exercises.rs && ./exercises
// Розв'язок для викладача.

// Допоміжна: зібрати адресу з чотирьох чисел (готова, не змінюй).
fn make_ip(a: u8, b: u8, c: u8, d: u8) -> u32 {
    u32::from_be_bytes([a, b, c, d])
}

// Вправа 1 (★). Число -> "a.b.c.d". Зроби це зсувами і масками (ip >> 24, (ip >> 16) & 0xFF ...);
// готовий std::net::Ipv4Addr::from(ip).to_string() - для перевірки себе.
fn ip_to_string(ip: u32) -> String {
    format!(
        "{}.{}.{}.{}",
        ip >> 24,
        (ip >> 16) & 0xFF,
        (ip >> 8) & 0xFF,
        ip & 0xFF
    )
}

// Вправа 2 (★★). Рядок "a.b.c.d" -> число. Рівно 4 частини, кожна - тільки цифри (1-3 шт.),
// значення 0..=255. Інакше - None.
// Підказка: text.split('.'), part.parse::<u8>() (але "+5" u8 теж розбере - перевір цифри самостійно).
fn parse_ip(text: &str) -> Option<u32> {
    let mut ip = 0u32;
    let mut parts = 0;
    for part in text.split('.') {
        if part.is_empty() || part.len() > 3 || !part.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        ip = ip << 8 | u32::from(part.parse::<u8>().ok()?);
        parts += 1;
    }
    (parts == 4).then_some(ip)
}

// Вправа 3 (★★). Розбір CIDR "192.168.10.37/26": адреса + префікс 0..=32.
// Невірний формат (немає '/', префікс не число або > 32, погана адреса) -> None.
// Підказка: text.split_once('/') розріже рядок на дві частини.
fn parse_cidr(text: &str) -> Option<(u32, u32)> {
    let (addr, prefix) = text.split_once('/')?;
    let prefix: u32 = prefix.parse().ok()?;
    if prefix > 32 {
        return None;
    }
    Some((parse_ip(addr)?, prefix))
}

// Вправа 4 (★★). Усе про підмережу. mask - prefix одиниць зліва (обережно з prefix = 0:
// зсув 32-бітного числа на 32 - переповнення, у debug-збірці паніка! Підказка: checked_shl).
// hosts - кількість адрес для пристроїв: 2^(32-prefix) - 2; для /31 - 2 (канал точка-точка),
// для /32 - 1 (одна адреса). first_host/last_host для /31 і /32 - перша і остання адреси блоку.
#[derive(Debug, Default, PartialEq)]
struct Subnet {
    mask: u32,
    network: u32,
    broadcast: u32,
    first_host: u32,
    last_host: u32,
    hosts: u64,
}

fn calc_subnet(ip: u32, prefix: u32) -> Subnet {
    let mask = u32::MAX.checked_shl(32 - prefix).unwrap_or(0);
    let network = ip & mask;
    let broadcast = network | !mask;
    let block = 1u64 << (32 - prefix);
    if prefix >= 31 {
        return Subnet {
            mask,
            network,
            broadcast,
            first_host: network,
            last_host: broadcast,
            hosts: block,
        };
    }
    Subnet {
        mask,
        network,
        broadcast,
        first_host: network + 1,
        last_host: broadcast - 1,
        hosts: block - 2,
    }
}

// Вправа 5 (★). Чи в одній мережі дві адреси при заданому префіксі?
fn same_subnet(a: u32, b: u32, prefix: u32) -> bool {
    let mask = u32::MAX.checked_shl(32 - prefix).unwrap_or(0);
    a & mask == b & mask
}

// Вправа 6 (★★). Приватна адреса? 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16.
// (Ipv4Addr::from(ip).is_private() - готова версія, для перевірки себе.)
fn is_private(ip: u32) -> bool {
    same_subnet(ip, make_ip(10, 0, 0, 0), 8)
        || same_subnet(ip, make_ip(172, 16, 0, 0), 12)
        || same_subnet(ip, make_ip(192, 168, 0, 0), 16)
}

// Вправа 7 (★★★). Маска -> префікс: 255.255.255.192 -> Some(26). Якщо одиниці йдуть НЕ суцільно
// зліва (наприклад 255.0.255.0) - це не маска, None. Підказка: mask.leading_ones().
fn mask_to_prefix(mask: u32) -> Option<u32> {
    let prefix = mask.leading_ones();
    (mask.count_ones() == prefix).then_some(prefix)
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

    check(
        ip_to_string(make_ip(192, 168, 10, 37)) == "192.168.10.37",
        "1: 192.168.10.37",
    );
    check(
        ip_to_string(0) == "0.0.0.0" && ip_to_string(u32::MAX) == "255.255.255.255",
        "1: 0.0.0.0 і 255.255.255.255",
    );

    check(
        parse_ip("10.20.0.5") == Some(make_ip(10, 20, 0, 5)),
        "2: 10.20.0.5",
    );
    check(parse_ip("192.168.1.256").is_none(), "2: 256 - помилка");
    check(
        parse_ip("192.168.1").is_none() && parse_ip("1.2.3.4.5").is_none(),
        "2: 3 або 5 частин - помилка",
    );
    check(
        parse_ip("1.2..4").is_none() && parse_ip("a.b.c.d").is_none() && parse_ip("").is_none(),
        "2: порожні частини і букви",
    );
    check(parse_ip("1.2.3.+4").is_none(), "2: знак + - помилка");

    check(
        parse_cidr("192.168.10.37/26") == Some((make_ip(192, 168, 10, 37), 26)),
        "3: 192.168.10.37/26",
    );
    check(parse_cidr("0.0.0.0/0") == Some((0, 0)), "3: 0.0.0.0/0");
    check(
        parse_cidr("10.0.0.1/33").is_none()
            && parse_cidr("10.0.0.1").is_none()
            && parse_cidr("10.0.0.1/").is_none()
            && parse_cidr("10.0.0.1/x").is_none()
            && parse_cidr("10.0.0/8").is_none(),
        "3: /33, без префікса, порожній і нечисловий префікс, погана адреса - помилка",
    );

    let s = calc_subnet(make_ip(192, 168, 10, 37), 26);
    check(
        s.mask == make_ip(255, 255, 255, 192),
        "4: маска /26 = 255.255.255.192",
    );
    check(
        s.network == make_ip(192, 168, 10, 0) && s.broadcast == make_ip(192, 168, 10, 63),
        "4: мережа .0, broadcast .63",
    );
    check(
        s.first_host == make_ip(192, 168, 10, 1)
            && s.last_host == make_ip(192, 168, 10, 62)
            && s.hosts == 62,
        "4: хости .1 - .62, усього 62",
    );
    let big = calc_subnet(make_ip(10, 1, 2, 3), 8);
    check(
        big.network == make_ip(10, 0, 0, 0)
            && big.broadcast == make_ip(10, 255, 255, 255)
            && big.hosts == 16_777_214,
        "4: 10.1.2.3/8",
    );
    let all = calc_subnet(make_ip(8, 8, 8, 8), 0);
    check(
        all.mask == 0 && all.network == 0 && all.hosts == 4_294_967_294,
        "4: /0 без переповнення",
    );
    let p2p = calc_subnet(make_ip(10, 0, 0, 1), 31);
    check(
        p2p.hosts == 2
            && p2p.first_host == make_ip(10, 0, 0, 0)
            && p2p.last_host == make_ip(10, 0, 0, 1),
        "4: /31 - 2 адреси",
    );
    let one = calc_subnet(make_ip(10, 0, 0, 7), 32);
    check(
        one.hosts == 1
            && one.first_host == make_ip(10, 0, 0, 7)
            && one.last_host == make_ip(10, 0, 0, 7),
        "4: /32 - 1 адреса",
    );

    check(
        same_subnet(make_ip(192, 168, 10, 37), make_ip(192, 168, 10, 20), 26),
        "5: .37 і .20 у /26 - так",
    );
    check(
        !same_subnet(make_ip(192, 168, 10, 37), make_ip(192, 168, 10, 70), 26),
        "5: .37 і .70 у /26 - ні",
    );
    check(
        same_subnet(make_ip(192, 168, 10, 37), make_ip(192, 168, 10, 70), 24),
        "5: .37 і .70 у /24 - так",
    );
    check(
        same_subnet(make_ip(1, 2, 3, 4), make_ip(200, 1, 1, 1), 0),
        "5: /0 - усе в одній мережі",
    );

    check(
        is_private(make_ip(10, 20, 0, 5)) && is_private(make_ip(192, 168, 1, 1)),
        "6: 10.x і 192.168.x - приватні",
    );
    check(
        is_private(make_ip(172, 16, 0, 1)) && is_private(make_ip(172, 31, 255, 254)),
        "6: 172.16-172.31 - приватні",
    );
    check(
        !is_private(make_ip(172, 32, 0, 1)) && !is_private(make_ip(8, 8, 8, 8)),
        "6: 172.32.0.1 і 8.8.8.8 - публічні",
    );

    check(
        mask_to_prefix(make_ip(255, 255, 255, 192)) == Some(26),
        "7: 255.255.255.192 -> 26",
    );
    check(
        mask_to_prefix(0) == Some(0) && mask_to_prefix(u32::MAX) == Some(32),
        "7: 0 -> 0, 255.255.255.255 -> 32",
    );
    check(
        mask_to_prefix(make_ip(255, 0, 255, 0)).is_none(),
        "7: 255.0.255.0 - не маска",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

// Урок 5. Таблиця маршрутизації і longest prefix match - як роутер вибирає маршрут.
// Збірка: rustc --edition 2024 example.rs && ./example
use std::net::Ipv4Addr;

struct Route {
    dest: &'static str, // для друку, наприклад "10.20.0.0/24"
    network: Ipv4Addr,
    prefix: u32,
    via: Option<&'static str>, // шлюз; None - мережа підключена напряму
    dev: &'static str,         // інтерфейс
}

fn mask_of(prefix: u32) -> u32 {
    u32::MAX.checked_shl(32 - prefix).unwrap_or(0)
}

// Серед УСІХ маршрутів, що підходять, перемагає найдовший префікс (найточніший).
fn lookup(table: &[Route], ip: Ipv4Addr) -> Option<&Route> {
    table
        .iter()
        .filter(|r| u32::from(ip) & mask_of(r.prefix) == u32::from(r.network))
        .max_by_key(|r| r.prefix)
}

fn main() {
    // Таблиця роутера наземного пункту (як у виводі `ip route`)
    #[rustfmt::skip]
    let table = [
        Route { dest: "default", network: Ipv4Addr::new(0, 0, 0, 0), prefix: 0, via: Some("203.0.113.1"), dev: "wan0" },          // інтернет
        Route { dest: "192.168.1.0/24", network: Ipv4Addr::new(192, 168, 1, 0), prefix: 24, via: None, dev: "lan0" },             // ноутбуки операторів
        Route { dest: "10.20.0.0/16", network: Ipv4Addr::new(10, 20, 0, 0), prefix: 16, via: Some("192.168.1.254"), dev: "lan0" }, // усі борти - через модем
        Route { dest: "10.20.7.0/24", network: Ipv4Addr::new(10, 20, 7, 0), prefix: 24, via: Some("192.168.1.253"), dev: "lan0" }, // борт 7 - через ретранслятор
        Route { dest: "10.20.7.5/32", network: Ipv4Addr::new(10, 20, 7, 5), prefix: 32, via: None, dev: "test0" },                // стендовий борт на столі
    ];

    println!("Таблиця:");
    for r in &table {
        match r.via {
            None => println!("  {} dev {}", r.dest, r.dev),
            Some(via) => println!("  {} via {via} dev {}", r.dest, r.dev),
        }
    }

    println!("\nКуди піде пакет:");
    for target in [
        "192.168.1.37",
        "10.20.3.9",
        "10.20.7.9",
        "10.20.7.5",
        "8.8.8.8",
    ] {
        let ip: Ipv4Addr = target.parse().expect("адреса в таблиці правильна");
        let Some(r) = lookup(&table, ip) else {
            println!("  {target} -> маршруту немає: Network is unreachable");
            continue;
        };
        let how = match r.via {
            None => format!("напряму у {}", r.dev),
            Some(via) => format!("через {via} у {}", r.dev),
        };
        println!("  {target} -> маршрут {} (/{}): {how}", r.dest, r.prefix);
    }
}

// Урок 5. Вправи: longest prefix match, TTL, наступний вузол, шлях пакета, NAT.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises
#![allow(unused)]

fn make_ip(a: u8, b: u8, c: u8, d: u8) -> u32 {
    u32::from_be_bytes([a, b, c, d])
}

struct Route {
    network: u32,
    prefix: u32,
    gateway: Option<u32>, // None - мережа підключена напряму
    metric: u32,          // менше - краще
}

// Вправа 1 (★). Чи підходить маршрут для адреси ip? (prefix 0 підходить усім; обережно зі зсувом на 32)
fn route_matches(r: &Route, ip: u32) -> bool {
    // TODO
    false
}

// Вправа 2 (★★). Longest prefix match: індекс найкращого маршруту або None, якщо жоден не підходить.
// Найдовший префікс перемагає. Однаковий префікс - менша метрика. Однакові і префікс, і метрика -
// той, що раніше в таблиці.
fn best_route(table: &[Route], ip: u32) -> Option<usize> {
    // TODO
    Some(0)
}

// Вправа 3 (★). Наступний вузол для пакета: шлюз маршруту, а якщо мережа напряму - сам ip.
// Маршруту немає -> None («Network is unreachable»).
fn next_hop(table: &[Route], ip: u32) -> Option<u32> {
    // TODO
    Some(0)
}

// Вправа 4 (★). Роутер пересилає пакет: зменшує TTL на 1. Якщо після цього TTL == 0 (або він уже
// був 0) - пакет знищується: повернути false (роутер шле назад ICMP "Time exceeded" - на цьому
// працює traceroute). Інакше true. Підказка: saturating_sub не дасть u8 піти нижче нуля.
fn forward_ttl(ttl: &mut u8) -> bool {
    // TODO
    false
}

// Вправа 5 (★★★). Шлях пакета через кілька роутерів (як traceroute).
// У кожного роутера таблиця, де next - ІМ'Я наступного роутера (None - адресат поруч,
// доставити напряму). Маршрут вибирається longest prefix match серед (network, prefix).
// Почати з start, повернути імена всіх роутерів по дорозі (разом зі start).
// Немає маршруту -> порожній Vec. Петля: якщо роутерів у шляху стало більше за ttl -> порожній Vec.
struct NamedRoute {
    network: u32,
    prefix: u32,
    next: Option<&'static str>,
}

struct Router {
    name: &'static str,
    routes: Vec<NamedRoute>,
}

fn trace_path(routers: &[Router], start: &'static str, dst: u32, ttl: usize) -> Vec<&'static str> {
    // TODO
    Vec::new()
}

// Вправа 6 (★★). NAT (маскарадинг). Багато приватних адрес виходять в інтернет з однієї публічної.
// outbound: для пари (приватна ip, порт) повернути публічний порт. Нова пара отримує наступний
// вільний порт, починаючи з 40000; та сама пара - той самий порт. Таблиця повна (NAT_SIZE) - None.
// inbound: за публічним портом знайти пару; немає - None (чужий пакет відкидається).
const NAT_SIZE: usize = 64;

struct Nat {
    entries: Vec<(u32, u16, u16)>, // (приватна ip, приватний порт, публічний порт)
    next_port: u16,
}

impl Nat {
    fn new() -> Self {
        Nat {
            entries: Vec::new(),
            next_port: 40000,
        }
    }

    fn outbound(&mut self, ip: u32, port: u16) -> Option<u16> {
        // TODO
        Some(0)
    }

    fn inbound(&self, public_port: u16) -> Option<(u32, u16)> {
        // TODO
        Some((0, 0))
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

    #[rustfmt::skip]
    let table = [
        Route { network: 0, prefix: 0, gateway: Some(make_ip(203, 0, 113, 1)), metric: 100 },                     // 0: default
        Route { network: make_ip(192, 168, 1, 0), prefix: 24, gateway: None, metric: 0 },                         // 1: напряму
        Route { network: make_ip(10, 20, 0, 0), prefix: 16, gateway: Some(make_ip(192, 168, 1, 254)), metric: 10 }, // 2: борти через модем
        Route { network: make_ip(10, 20, 7, 0), prefix: 24, gateway: Some(make_ip(192, 168, 1, 253)), metric: 10 }, // 3: борт 7 - ретранслятор
        Route { network: make_ip(10, 20, 7, 0), prefix: 24, gateway: Some(make_ip(192, 168, 1, 252)), metric: 5 },  // 4: те саме, краща метрика
    ];

    check(
        route_matches(&table[2], make_ip(10, 20, 3, 9)),
        "1: 10.20.3.9 підходить під 10.20.0.0/16",
    );
    check(
        !route_matches(&table[2], make_ip(10, 21, 0, 1)),
        "1: 10.21.0.1 не підходить під 10.20.0.0/16",
    );
    check(
        route_matches(&table[0], make_ip(8, 8, 8, 8)),
        "1: default (/0) підходить усім",
    );

    check(
        best_route(&table, make_ip(10, 20, 3, 9)) == Some(2),
        "2: 10.20.3.9 -> /16",
    );
    check(
        best_route(&table, make_ip(10, 20, 7, 9)) == Some(4),
        "2: 10.20.7.9 -> /24 з меншою метрикою",
    );
    check(
        best_route(&table, make_ip(8, 8, 8, 8)) == Some(0),
        "2: 8.8.8.8 -> default",
    );
    check(
        best_route(&table[1..3], make_ip(8, 8, 8, 8)).is_none(),
        "2: без default -> None",
    );
    check(
        best_route(&[], make_ip(1, 1, 1, 1)).is_none(),
        "2: порожня таблиця -> None",
    );

    check(
        next_hop(&table, make_ip(192, 168, 1, 37)) == Some(make_ip(192, 168, 1, 37)),
        "3: своя мережа -> сам адресат",
    );
    check(
        next_hop(&table, make_ip(10, 20, 3, 9)) == Some(make_ip(192, 168, 1, 254)),
        "3: борт -> модем .254",
    );
    check(
        next_hop(&table[1..2], make_ip(8, 8, 8, 8)).is_none()
            && next_hop(&table, make_ip(8, 8, 8, 8)).is_some(),
        "3: маршруту немає -> None",
    );

    let mut ttl = 64;
    check(
        forward_ttl(&mut ttl) && ttl == 63,
        "4: 64 -> 63, пересилаємо",
    );
    ttl = 1;
    check(!forward_ttl(&mut ttl) && ttl == 0, "4: 1 -> 0, знищуємо");
    ttl = 0;
    check(!forward_ttl(&mut ttl) && ttl == 0, "4: 0 - знищуємо");

    let uav = make_ip(10, 20, 0, 5);
    let route = |network, prefix, next| NamedRoute {
        network,
        prefix,
        next,
    };
    let mut net = vec![
        Router {
            name: "gcs",
            routes: vec![route(0, 0, Some("rtr"))],
        },
        Router {
            name: "rtr",
            routes: vec![
                route(make_ip(10, 20, 0, 0), 24, Some("modem")),
                route(make_ip(192, 168, 1, 0), 24, None),
            ],
        },
        Router {
            name: "modem",
            routes: vec![
                route(make_ip(10, 20, 0, 0), 24, None),
                route(0, 0, Some("rtr")),
            ],
        },
    ];
    check(
        trace_path(&net, "gcs", uav, 64) == ["gcs", "rtr", "modem"],
        "5: gcs -> rtr -> modem",
    );
    check(
        trace_path(&net, "rtr", make_ip(192, 168, 1, 10), 64) == ["rtr"],
        "5: адресат поруч",
    );
    check(
        trace_path(&net, "rtr", make_ip(8, 8, 8, 8), 64).is_empty(),
        "5: немає маршруту -> порожньо",
    );
    // помилка конфігурації: default у модем, а модем - назад
    net[1].routes.push(route(0, 0, Some("modem")));
    check(
        trace_path(&net, "rtr", make_ip(8, 8, 8, 8), 16).is_empty()
            && trace_path(&net, "gcs", uav, 64).len() == 3,
        "5: петля rtr <-> modem -> порожньо",
    );

    let mut nat = Nat::new();
    let laptop = make_ip(192, 168, 1, 37);
    let pi = make_ip(192, 168, 1, 50);
    check(
        nat.outbound(laptop, 51000) == Some(40000),
        "6: перше з'єднання -> 40000",
    );
    check(
        nat.outbound(pi, 51000) == Some(40001),
        "6: інший пристрій з тим самим портом -> 40001",
    );
    check(
        nat.outbound(laptop, 51000) == Some(40000),
        "6: та сама пара -> той самий порт",
    );
    check(
        nat.inbound(40001) == Some((pi, 51000)),
        "6: відповідь на 40001 -> Pi:51000",
    );
    check(
        nat.inbound(45000).is_none(),
        "6: невідомий порт - відкинути",
    );
    let mut busy = Nat::new();
    for p in 0..NAT_SIZE as u16 {
        busy.outbound(laptop, p);
    }
    check(busy.outbound(pi, 1).is_none(), "6: таблиця повна -> None");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

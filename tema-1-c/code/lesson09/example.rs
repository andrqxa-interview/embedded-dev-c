// Урок 9. Структури, методи, enum з даними, модулі.
// Збірка: rustc --edition 2024 example.rs && ./example
// (rustc сам знайде battery.rs поруч - через рядок "mod battery;")

mod battery; // підключити модуль з файлу battery.rs
use battery::Battery;

#[derive(Debug, Clone, Copy, PartialEq)]
struct GeoPoint {
    lat: f64, // широта, градуси
    lon: f64, // довгота, градуси
}

#[allow(dead_code)] // у прикладі використовуємо не всі режими
#[derive(Debug, Clone, Copy, PartialEq)]
enum FlightMode {
    Stabilize,
    Loiter,
    Rtl,
    Land,
}

impl FlightMode {
    fn name(self) -> &'static str {
        match self {
            FlightMode::Stabilize => "STABILIZE",
            FlightMode::Loiter => "LOITER",
            FlightMode::Rtl => "RTL",
            FlightMode::Land => "LAND",
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Telemetry {
    time_ms: u32,
    position: GeoPoint, // структура всередині структури
    altitude: f32,
    mode: FlightMode,
}

impl Telemetry {
    fn print(&self) {
        println!(
            "t={} мс  {:.5}, {:.5}  alt={:.1} м  {}",
            self.time_ms,
            self.position.lat,
            self.position.lon,
            self.altitude,
            self.mode.name()
        );
    }
}

// enum, варіанти якого несуть різні дані
#[derive(Debug)]
enum Command {
    Takeoff { altitude: f32 },
    Goto(GeoPoint),
    Land,
}

// "Новий тип" над f32: висоту в метрах не сплутаєш з напругою
#[derive(Debug, Clone, Copy)]
struct Meters(f32);

fn main() {
    println!("=== struct ===");
    let mut t = Telemetry {
        time_ms: 1000,
        position: GeoPoint { lat: 50.45010, lon: 30.52340 },
        altitude: 35.5,
        mode: FlightMode::Loiter,
    };
    t.print();
    t.altitude = 42.0;
    t.mode = FlightMode::Rtl;
    t.print();
    println!("size_of::<Telemetry>() = {} байт", std::mem::size_of::<Telemetry>());

    println!("=== масив структур: маршрут ===");
    let route = [
        GeoPoint { lat: 50.4501, lon: 30.5234 },
        GeoPoint { lat: 50.4520, lon: 30.5260 },
        GeoPoint { lat: 50.4535, lon: 30.5301 },
    ];
    for (i, wp) in route.iter().enumerate() {
        println!("WP{}: {:.4}, {:.4}", i + 1, wp.lat, wp.lon);
    }

    println!("=== модуль battery ===");
    let mut pack = Battery::new(4, 5000);
    println!("старт: {}% ({}S)", pack.percent(), pack.cells());
    for minute in 1..=4 {
        pack.consume(1000);
        print!("хв {minute}: {}%", pack.percent());
        if pack.is_low() {
            print!(" - LOW, повертаємося");
        }
        println!();
    }

    println!("=== enum з даними ===");
    let mission = [
        Command::Takeoff { altitude: 30.0 },
        Command::Goto(route[1]),
        Command::Land,
    ];
    for cmd in &mission {
        match cmd {
            Command::Takeoff { altitude } => println!("зліт на {altitude} м"),
            Command::Goto(p) => println!("летимо до {:.4}, {:.4}", p.lat, p.lon),
            Command::Land => println!("посадка"),
        }
    }
    println!("{:?}", mission[0]);

    println!("=== newtype і байти ===");
    let alt = Meters(35.5);
    println!("висота {} м", alt.0);
    println!("15.4f32 у байтах (little-endian): {:02x?}", 15.4f32.to_le_bytes());
}

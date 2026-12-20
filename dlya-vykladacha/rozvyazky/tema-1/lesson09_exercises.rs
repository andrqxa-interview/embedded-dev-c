// Урок 9. Розв'язки вправ: структури, методи, enum з даними, newtype.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Point2D {
    x: f64, // метри на схід від старту
    y: f64, // метри на північ від старту
}

impl Point2D {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    // Вправа 1 (★): відстань до іншої точки (теорема Піфагора).
    // Підказка: (dx * dx + dy * dy).sqrt() або dx.hypot(dy).
    fn distance(&self, other: &Point2D) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

#[derive(Debug, Clone, Copy)]
struct TelemetryPacket {
    altitude: f32,
    battery: i32,
    satellites: i32,
}

impl TelemetryPacket {
    // Вправа 2 (★): чи правдоподібний пакет:
    // altitude від -50 до 1000, battery від 0 до 100, satellites від 0 до 40 (усе включно).
    fn is_valid(&self) -> bool {
        (-50.0..=1000.0).contains(&self.altitude)
            && (0..=100).contains(&self.battery)
            && (0..=40).contains(&self.satellites)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum FlightMode {
    Stabilize,
    Loiter,
    Rtl,
    Land,
}

impl FlightMode {
    // Вправа 3 (★): режим за номером з протоколу MAVLink (custom_mode в ArduCopter):
    // 0 -> Stabilize, 5 -> Loiter, 6 -> Rtl, 9 -> Land, інше -> None.
    // Self - це скорочення для імені типу, всередині impl: Self::Loiter.
    fn from_mavlink(custom_mode: u32) -> Option<Self> {
        match custom_mode {
            0 => Some(Self::Stabilize),
            5 => Some(Self::Loiter),
            6 => Some(Self::Rtl),
            9 => Some(Self::Land),
            _ => None,
        }
    }
}

// Вправа 4 (★★): статистика висоти польоту.
// new - "порожня" статистика. add - додати вимір висоти.
// average - середня висота або None, якщо вимірів немає. max - максимум або None.
#[derive(Debug)]
struct FlightStats {
    count: u32,
    sum: f64,
    max: f64,
}

impl FlightStats {
    fn new() -> Self {
        Self { count: 0, sum: 0.0, max: 0.0 }
    }

    fn add(&mut self, altitude: f64) {
        if self.count == 0 || altitude > self.max {
            self.max = altitude;
        }
        self.count += 1;
        self.sum += altitude;
    }

    fn average(&self) -> Option<f64> {
        (self.count > 0).then(|| self.sum / self.count as f64)
    }

    fn max(&self) -> Option<f64> {
        (self.count > 0).then_some(self.max)
    }
}

// Вправа 5 (★★★): маршрут з місцем на ROUTE_MAX точок - без купи, як у прошивці.
// add - додати точку в кінець; якщо місця немає - повернути Err(RouteFull).
// length - сумарна довжина маршруту (сума відстаней між сусідніми точками).
// points - зріз лише заповнених точок.
const ROUTE_MAX: usize = 4;

#[derive(Debug, PartialEq)]
struct RouteFull; // структура без полів - просто "назва помилки"

struct Route {
    points: [Point2D; ROUTE_MAX],
    count: usize,
}

impl Route {
    fn new() -> Self {
        Self { points: [Point2D::default(); ROUTE_MAX], count: 0 }
    }

    fn add(&mut self, p: Point2D) -> Result<(), RouteFull> {
        if self.count == ROUTE_MAX {
            return Err(RouteFull);
        }
        self.points[self.count] = p;
        self.count += 1;
        Ok(())
    }

    fn points(&self) -> &[Point2D] {
        &self.points[..self.count]
    }

    fn length(&self) -> f64 {
        self.points().windows(2).map(|w| w[0].distance(&w[1])).sum()
    }
}

// Вправа 6 (★★): команди місії - enum, варіанти якого несуть дані.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Command {
    Takeoff { altitude: f64 },
    Goto(Point2D),
    Loiter { seconds: u32 },
    Rtl,
    Land,
}

impl Command {
    // Чи потрібен GPS для цієї команди: Goto і Rtl - так, решта - ні.
    fn needs_gps(&self) -> bool {
        matches!(self, Command::Goto(_) | Command::Rtl)
    }

    // Скільки секунд займе команда: Takeoff - altitude / 2.0 (набір 2 м/с) округлено вгору,
    // Loiter - seconds, Land - 15, Goto і Rtl - None (залежить від відстані).
    fn fixed_duration_s(&self) -> Option<u32> {
        match self {
            Command::Takeoff { altitude } => Some((altitude / 2.0).ceil() as u32),
            Command::Loiter { seconds } => Some(*seconds),
            Command::Land => Some(15),
            Command::Goto(_) | Command::Rtl => None,
        }
    }
}

// Вправа 7 (★★): newtype - різні одиниці різними типами.
// Meters і Feet обгортають f64, але сплутати їх неможливо: функція, що чекає Meters,
// не прийме Feet. 1 фут = 0.3048 м.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(f64);
#[derive(Debug, Clone, Copy, PartialEq)]
struct Feet(f64);

impl Feet {
    fn to_meters(self) -> Meters {
        Meters(self.0 * 0.3048)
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

    let a = Point2D::new(0.0, 0.0);
    let b = Point2D::new(3.0, 4.0);
    check((a.distance(&b) - 5.0).abs() < 1e-9, "distance((0,0), (3,4)) == 5");
    check(b.distance(&b) == 0.0, "distance(p, p) == 0");

    let ok = TelemetryPacket { altitude: 35.5, battery: 87, satellites: 9 };
    check(ok.is_valid(), "is_valid(35.5 м, 87%, 9 супутників)");
    check(TelemetryPacket { altitude: 1000.0, battery: 0, satellites: 40 }.is_valid(), "is_valid на межах");
    check(!TelemetryPacket { altitude: 1200.0, ..ok }.is_valid(), "!is_valid(висота 1200)");
    check(!TelemetryPacket { battery: 101, ..ok }.is_valid(), "!is_valid(заряд 101)");
    check(!TelemetryPacket { satellites: -1, ..ok }.is_valid(), "!is_valid(супутників -1)");

    check(FlightMode::from_mavlink(5) == Some(FlightMode::Loiter), "from_mavlink(5) == Loiter");
    check(FlightMode::from_mavlink(9) == Some(FlightMode::Land), "from_mavlink(9) == Land");
    check(FlightMode::from_mavlink(0) == Some(FlightMode::Stabilize), "from_mavlink(0) == Stabilize");
    check(FlightMode::from_mavlink(42).is_none(), "from_mavlink(42) == None");

    let mut stats = FlightStats::new();
    check(stats.average().is_none() && stats.max().is_none(), "порожня статистика -> None");
    stats.add(10.0);
    stats.add(30.0);
    stats.add(20.0);
    check(stats.average() == Some(20.0), "average(10, 30, 20) == 20");
    check(stats.max() == Some(30.0), "max(10, 30, 20) == 30");
    let mut neg = FlightStats::new();
    neg.add(-5.0);
    check(neg.max() == Some(-5.0), "max(-5) == -5 (не 0!)");

    let mut route = Route::new();
    check(route.length() == 0.0, "length(порожній) == 0");
    check(route.add(Point2D::new(0.0, 0.0)).is_ok(), "add(0,0)");
    check(route.add(Point2D::new(3.0, 4.0)).is_ok(), "add(3,4)");
    check(route.add(Point2D::new(3.0, 10.0)).is_ok(), "add(3,10)");
    check(route.points().len() == 3, "points().len() == 3");
    check((route.length() - 11.0).abs() < 1e-9, "length == 5 + 6 = 11");
    check(route.add(Point2D::new(0.0, 10.0)).is_ok(), "add 4-ї точки");
    check(route.add(Point2D::new(9.0, 9.0)) == Err(RouteFull), "add 5-ї -> Err(RouteFull)");
    check(route.points().len() == 4, "після переповнення точок 4");

    let goto = Command::Goto(Point2D::new(100.0, 50.0));
    check(goto.needs_gps() && Command::Rtl.needs_gps(), "Goto і Rtl потребують GPS");
    check(!Command::Land.needs_gps() && !Command::Takeoff { altitude: 10.0 }.needs_gps(), "Land і Takeoff - ні");
    check(Command::Takeoff { altitude: 25.0 }.fixed_duration_s() == Some(13), "Takeoff(25 м) == 13 с");
    check(Command::Loiter { seconds: 30 }.fixed_duration_s() == Some(30), "Loiter(30) == 30 с");
    check(Command::Land.fixed_duration_s() == Some(15), "Land == 15 с");
    check(goto.fixed_duration_s().is_none(), "Goto == None");

    check((Feet(100.0).to_meters().0 - 30.48).abs() < 1e-9, "100 футів == 30.48 м");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

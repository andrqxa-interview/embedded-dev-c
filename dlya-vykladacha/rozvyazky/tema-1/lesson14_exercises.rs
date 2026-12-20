// Урок 14. Розв'язки вправ: трейти, узагальнення, стандартні трейти, шаблон embedded-hal.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises

use std::fmt;
use std::ops::{Add, Mul, Sub};
use std::str::FromStr;

// Вправа 1 (★): Display для GeoPoint: "50.45010, 30.52340" (5 знаків після коми, через кому і пробіл).
#[derive(Debug, Clone, Copy, PartialEq)]
struct GeoPoint {
    lat: f64,
    lon: f64,
}

impl fmt::Display for GeoPoint {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.5}, {:.5}", self.lat, self.lon)
    }
}

// Вправа 2 (★★): арифметика векторів: a + b, a - b (покоординатно) і a * k (множення на число).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        Vec2 { x: self.x + o.x, y: self.y + o.y }
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, o: Vec2) -> Vec2 {
        Vec2 { x: self.x - o.x, y: self.y - o.y }
    }
}

impl Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f64) -> Vec2 {
        Vec2 { x: self.x * k, y: self.y * k }
    }
}

// Вправа 3 (★★): геозони різної форми за одним трейтом.
// Circle містить точку, якщо відстань до центру <= radius.
// Rect містить точку, якщо min.x <= x <= max.x і min.y <= y <= max.y.
// any_violation - чи потрапляє точка хоча б в одну ЗАБОРОНЕНУ зону.
trait Zone {
    fn contains(&self, p: Vec2) -> bool;
}

struct Circle {
    center: Vec2,
    radius: f64,
}

struct Rect {
    min: Vec2,
    max: Vec2,
}

impl Zone for Circle {
    fn contains(&self, p: Vec2) -> bool {
        let d = p - self.center;
        d.x.hypot(d.y) <= self.radius
    }
}

impl Zone for Rect {
    fn contains(&self, p: Vec2) -> bool {
        (self.min.x..=self.max.x).contains(&p.x) && (self.min.y..=self.max.y).contains(&p.y)
    }
}

fn any_violation(no_fly: &[&dyn Zone], p: Vec2) -> bool {
    no_fly.iter().any(|zone| zone.contains(p))
}

// Вправа 4 (★★): узагальнений максимум для будь-якого типу, який можна порівнювати і копіювати.
// max_of(&[3, 9, 2]) == Some(9), max_of(&[1.5, -2.0]) == Some(1.5), max_of::<i32>(&[]) == None.
fn max_of<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut best = *items.first()?;
    for &item in &items[1..] {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

// Вправа 5 (★★★): ковзне середнє останніх N значень БЕЗ купи (const generics).
// push додає значення (найстаріше витісняється, коли їх уже N).
// average - середнє того, що є, або None, якщо ще нічого не додано.
struct MovingAverage<const N: usize> {
    buf: [f32; N],
    len: usize,  // скільки значень зараз у буфері (не більше N)
    next: usize, // куди писати наступне
}

impl<const N: usize> MovingAverage<N> {
    fn new() -> Self {
        Self { buf: [0.0; N], len: 0, next: 0 }
    }

    fn push(&mut self, v: f32) {
        self.buf[self.next] = v;
        self.next = (self.next + 1) % N;
        self.len = (self.len + 1).min(N);
    }

    fn average(&self) -> Option<f32> {
        if self.len == 0 {
            return None;
        }
        let sum: f32 = self.buf[..self.len].iter().sum();
        Some(sum / self.len as f32)
    }
}

// Вправа 6 (★★★): шаблон embedded-hal. Драйвер Blinker працює з БУДЬ-ЯКИМ виводом,
// що реалізує OutputPin. На ПК підставляємо MockPin і перевіряємо драйвер тестом.
// MockPin: set_high/set_low змінюють high і збільшують switches на 1.
// Blinker::toggle - перемкнути вивід у протилежний стан; blink(n) - n разів увімкнути і вимкнути.
trait OutputPin {
    fn set_high(&mut self);
    fn set_low(&mut self);
    fn is_set_high(&self) -> bool;
}

#[derive(Default)]
struct MockPin {
    high: bool,
    switches: u32,
}

impl OutputPin for MockPin {
    fn set_high(&mut self) {
        self.high = true;
        self.switches += 1;
    }
    fn set_low(&mut self) {
        self.high = false;
        self.switches += 1;
    }
    fn is_set_high(&self) -> bool {
        self.high
    }
}

struct Blinker<P: OutputPin> {
    pin: P,
}

impl<P: OutputPin> Blinker<P> {
    fn toggle(&mut self) {
        if self.pin.is_set_high() {
            self.pin.set_low();
        } else {
            self.pin.set_high();
        }
    }

    fn blink(&mut self, n: u32) {
        for _ in 0..n {
            self.pin.set_high();
            self.pin.set_low();
        }
    }
}

// Вправа 7 (★★): перетворення через стандартні трейти.
// From<Celsius> for Fahrenheit: F = C * 9 / 5 + 32. Після цього безкоштовно працює .into().
// FromStr for FlightMode: "STABILIZE" / "LOITER" / "RTL" / "LAND" (без урахування регістру) -> Ok,
// інше -> Err(UnknownMode). Після цього працює "rtl".parse::<FlightMode>().
#[derive(Debug, Clone, Copy, PartialEq)]
struct Celsius(f64);
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum FlightMode {
    Stabilize,
    Loiter,
    Rtl,
    Land,
}

#[derive(Debug, PartialEq)]
struct UnknownMode;

impl FromStr for FlightMode {
    type Err = UnknownMode;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_uppercase().as_str() {
            "STABILIZE" => Ok(FlightMode::Stabilize),
            "LOITER" => Ok(FlightMode::Loiter),
            "RTL" => Ok(FlightMode::Rtl),
            "LAND" => Ok(FlightMode::Land),
            _ => Err(UnknownMode),
        }
    }
}

// Вправа 8 (★★): метод трейту за замовчуванням. Реалізуй лише read для FakeAltimeter
// (повертає по черзі значення з масиву values, потім знову з початку).
// read_average(n) уже написаний у трейті - перевір, що він працює і для твого типу.
trait Sensor {
    fn read(&mut self) -> f32;

    fn read_average(&mut self, n: u32) -> f32 {
        let mut sum = 0.0;
        for _ in 0..n {
            sum += self.read();
        }
        sum / n as f32
    }
}

struct FakeAltimeter {
    values: [f32; 3],
    i: usize,
}

impl Sensor for FakeAltimeter {
    fn read(&mut self) -> f32 {
        let v = self.values[self.i];
        self.i = (self.i + 1) % self.values.len();
        v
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

    let home = GeoPoint { lat: 50.4501, lon: 30.5234 };
    check(home.to_string() == "50.45010, 30.52340", "Display для GeoPoint");
    check(format!("[{home}]") == "[50.45010, 30.52340]", "GeoPoint у format!");

    let a = Vec2 { x: 1.0, y: 2.0 };
    let b = Vec2 { x: 3.0, y: -1.0 };
    check(a + b == Vec2 { x: 4.0, y: 1.0 }, "Vec2 + Vec2");
    check(a - b == Vec2 { x: -2.0, y: 3.0 }, "Vec2 - Vec2");
    check(a * 2.0 == Vec2 { x: 2.0, y: 4.0 }, "Vec2 * 2.0");

    let airport = Circle { center: Vec2 { x: 0.0, y: 0.0 }, radius: 100.0 };
    let base = Rect { min: Vec2 { x: 200.0, y: 200.0 }, max: Vec2 { x: 300.0, y: 250.0 } };
    check(airport.contains(Vec2 { x: 60.0, y: 80.0 }), "коло: точка рівно на межі (100 м)");
    check(!airport.contains(Vec2 { x: 70.0, y: 80.0 }), "коло: точка за межею");
    check(base.contains(Vec2 { x: 250.0, y: 250.0 }), "прямокутник: точка на межі");
    check(!base.contains(Vec2 { x: 250.0, y: 251.0 }), "прямокутник: точка поза ним");
    let zones: [&dyn Zone; 2] = [&airport, &base];
    check(any_violation(&zones, Vec2 { x: 210.0, y: 210.0 }), "any_violation: у зоні бази");
    check(!any_violation(&zones, Vec2 { x: 150.0, y: 0.0 }), "any_violation: між зонами - вільно");
    check(!any_violation(&[], Vec2 { x: 0.0, y: 0.0 }), "any_violation: зон немає");

    check(max_of(&[3, 9, 2]) == Some(9), "max_of([3, 9, 2]) == Some(9)");
    check(max_of(&[1.5, -2.0]) == Some(1.5), "max_of([1.5, -2.0]) == Some(1.5)");
    check(max_of(&['a', 'z', 'k']) == Some('z'), "max_of(['a', 'z', 'k']) == Some('z')");
    check(max_of::<i32>(&[]).is_none(), "max_of([]) == None");

    let mut avg = MovingAverage::<3>::new();
    check(avg.average().is_none(), "MovingAverage: порожнє -> None");
    avg.push(10.0);
    avg.push(20.0);
    check(avg.average() == Some(15.0), "MovingAverage(10, 20) == 15");
    avg.push(30.0);
    avg.push(40.0);
    check(avg.average() == Some(30.0), "MovingAverage<3>(10, 20, 30, 40) == 30 (10 витіснено)");

    let mut blinker = Blinker { pin: MockPin::default() };
    blinker.toggle();
    check(blinker.pin.is_set_high(), "toggle: вимкнений -> увімкнений");
    blinker.toggle();
    check(!blinker.pin.is_set_high(), "toggle: увімкнений -> вимкнений");
    blinker.blink(3);
    check(blinker.pin.switches == 8 && !blinker.pin.is_set_high(), "blink(3): +6 перемикань (усього 8), наприкінці вимкнено");

    check(Fahrenheit::from(Celsius(100.0)) == Fahrenheit(212.0), "100 °C == 212 °F");
    let f: Fahrenheit = Celsius(-40.0).into();
    check(f == Fahrenheit(-40.0), "-40 °C == -40 °F через into()");

    check("RTL".parse::<FlightMode>() == Ok(FlightMode::Rtl), "\"RTL\".parse() == Rtl");
    check("loiter".parse::<FlightMode>() == Ok(FlightMode::Loiter), "\"loiter\".parse() == Loiter");
    check("FLIP".parse::<FlightMode>() == Err(UnknownMode), "\"FLIP\".parse() == Err");

    let mut alt = FakeAltimeter { values: [10.0, 20.0, 30.0], i: 0 };
    check(alt.read() == 10.0 && alt.read() == 20.0, "FakeAltimeter: 10, 20, ...");
    check(alt.read_average(4) == 22.5, "read_average(4) далі: (30 + 10 + 20 + 30) / 4 == 22.5");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

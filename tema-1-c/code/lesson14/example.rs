// Урок 14. Трейти і узагальнення: спільна поведінка різних типів.
// Збірка: rustc --edition 2024 example.rs && ./example

use std::fmt;
use std::ops::Add;

// ---------- Трейт: що вміє датчик ----------
#[derive(Debug)]
enum SensorError {
    NoResponse,
}

trait Sensor {
    fn name(&self) -> &str;
    fn read(&mut self) -> Result<f32, SensorError>;

    // метод за замовчуванням: реалізації отримують його "безкоштовно"
    fn read_or(&mut self, fallback: f32) -> f32 {
        self.read().unwrap_or(fallback)
    }
}

struct Barometer {
    pressure_hpa: f32,
}

impl Sensor for Barometer {
    fn name(&self) -> &str {
        "барометр"
    }
    fn read(&mut self) -> Result<f32, SensorError> {
        self.pressure_hpa -= 0.5; // імітація: дрон набирає висоту
        Ok(self.pressure_hpa)
    }
}

struct BrokenGps;

impl Sensor for BrokenGps {
    fn name(&self) -> &str {
        "GPS"
    }
    fn read(&mut self) -> Result<f32, SensorError> {
        Err(SensorError::NoResponse)
    }
}

// Узагальнена функція: працює з БУДЬ-ЯКИМ типом, що реалізує Sensor
fn average_of<S: Sensor>(sensor: &mut S, samples: u32) -> Option<f32> {
    let mut sum = 0.0;
    for _ in 0..samples {
        sum += sensor.read().ok()?;
    }
    Some(sum / samples as f32)
}

// ---------- Стандартні трейти: Display і Add ----------
#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({:.1}, {:.1})", self.x, self.y)
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, other: Vec2) -> Vec2 {
        Vec2 { x: self.x + other.x, y: self.y + other.y }
    }
}

// ---------- Узагальнена структура з const-параметром ----------
struct MovingAverage<const N: usize> {
    buf: [f32; N],
    len: usize,
    next: usize,
}

impl<const N: usize> MovingAverage<N> {
    fn new() -> Self {
        Self { buf: [0.0; N], len: 0, next: 0 }
    }
    fn push(&mut self, v: f32) -> f32 {
        self.buf[self.next] = v;
        self.next = (self.next + 1) % N;
        self.len = (self.len + 1).min(N);
        self.buf[..self.len].iter().sum::<f32>() / self.len as f32
    }
}

// ---------- Шаблон embedded-hal: драйвер не знає, яке залізо під ним ----------
trait OutputPin {
    fn set_high(&mut self);
    fn set_low(&mut self);
}

struct ConsolePin {
    name: &'static str,
}

impl OutputPin for ConsolePin {
    fn set_high(&mut self) {
        println!("  {} = 1", self.name);
    }
    fn set_low(&mut self) {
        println!("  {} = 0", self.name);
    }
}

struct Beeper<P: OutputPin> {
    pin: P,
}

impl<P: OutputPin> Beeper<P> {
    fn beep(&mut self, times: u32) {
        for _ in 0..times {
            self.pin.set_high();
            self.pin.set_low();
        }
    }
}

fn main() {
    println!("=== Трейт і метод за замовчуванням ===");
    let mut baro = Barometer { pressure_hpa: 1013.0 };
    let mut gps = BrokenGps;
    let p = baro.read_or(0.0); // спершу читаємо (&mut), потім беремо ім'я (&)
    println!("{}: {p:.1}", baro.name());
    let g = gps.read_or(-1.0);
    println!("{}: {g:.1} (запасне значення)", gps.name());

    println!("=== Узагальнена функція ===");
    println!("середнє барометра: {:?}", average_of(&mut baro, 4));
    println!("середнє GPS: {:?}", average_of(&mut gps, 4));

    println!("=== dyn: різні типи в одному списку ===");
    let mut sensors: Vec<Box<dyn Sensor>> = vec![Box::new(Barometer { pressure_hpa: 1000.0 }), Box::new(BrokenGps)];
    for s in sensors.iter_mut() {
        match s.read() {
            Ok(v) => println!("{}: {v:.1}", s.name()),
            Err(e) => println!("{}: помилка {e:?}", s.name()),
        }
    }

    println!("=== Display і Add ===");
    let pos = Vec2 { x: 10.0, y: 5.0 };
    let wind_drift = Vec2 { x: 0.5, y: -1.5 };
    println!("{pos} + {wind_drift} = {}", pos + wind_drift);

    println!("=== const generics: ковзне середнє на 3 ===");
    let mut avg = MovingAverage::<3>::new();
    for v in [10.0, 20.0, 30.0, 40.0] {
        println!("  додали {v} -> середнє {:.1}", avg.push(v));
    }

    println!("=== Драйвер поверх трейту ===");
    let mut beeper = Beeper { pin: ConsolePin { name: "PA5" } };
    beeper.beep(2);
}

// Урок 16. Час життя і розумні вказівники: Box, Rc, Weak, Cell, RefCell.
// Збірка: rustc --edition 2024 example.rs && ./example

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

// ---------- Структура з посиланням: живе не довше за рядок ----------
struct NmeaSentence<'a> {
    line: &'a str,
}

impl<'a> NmeaSentence<'a> {
    // повертає шматок ОРИГІНАЛЬНОГО рядка, а не self - тому час життя 'a
    fn field(&self, n: usize) -> Option<&'a str> {
        self.line.split(',').nth(n)
    }
}

// ---------- Рекурсивний тип: без Box розмір був би нескінченним ----------
enum Mission {
    Waypoint(u32),
    Sequence(Vec<Mission>),
    Repeat(u32, Box<Mission>),
}

// розгорнути місію в плоский список точок
fn flatten(m: &Mission, out: &mut Vec<u32>) {
    match m {
        Mission::Waypoint(id) => out.push(*id),
        Mission::Sequence(items) => items.iter().for_each(|i| flatten(i, out)),
        Mission::Repeat(times, inner) => (0..*times).for_each(|_| flatten(inner, out)),
    }
}

// ---------- Rc + RefCell: спільний стан кількох власників ----------
#[derive(Debug)]
struct Battery {
    used_mah: u32,
}

struct Consumer {
    name: &'static str,
    battery: Rc<RefCell<Battery>>,
}

impl Consumer {
    fn draw(&self, mah: u32) {
        self.battery.borrow_mut().used_mah += mah; // зміна через &self
        println!("  {} забрав {mah} мА·год", self.name);
    }
}

// ---------- Weak: посилання, яке не тримає об'єкт живим ----------
struct Drone {
    name: String,
}

struct GroundLink {
    drone: Weak<Drone>,
}

impl GroundLink {
    fn status(&self) -> String {
        match self.drone.upgrade() {
            Some(d) => format!("зв'язок з {}", d.name),
            None => "дрон зник".to_string(),
        }
    }
}

// ---------- Cell: лічильник усередині незмінного об'єкта ----------
struct Gyro {
    reads: Cell<u32>,
}

impl Gyro {
    fn read(&self) -> f32 {
        self.reads.set(self.reads.get() + 1);
        0.02
    }
}

fn main() {
    println!("=== Структура з часом життя ===");
    let raw = String::from("$GPGGA,123519,4807.038,N,01131.000,E");
    let sentence = NmeaSentence { line: &raw };
    let lat = sentence.field(2);
    drop(sentence); // структуру знищили, але lat посилається на raw - це законно
    println!("широта: {lat:?}");

    println!("=== Box: рекурсивна місія ===");
    let mission = Mission::Sequence(vec![
        Mission::Waypoint(1),
        Mission::Repeat(3, Box::new(Mission::Sequence(vec![Mission::Waypoint(2), Mission::Waypoint(3)]))),
        Mission::Waypoint(4),
    ]);
    let mut route = Vec::new();
    flatten(&mission, &mut route);
    println!("маршрут: {route:?}");
    println!("розмір Mission: {} байтів (Box - лише вказівник)", size_of::<Mission>());

    println!("=== Rc<RefCell>: одна батарея, два споживачі ===");
    let battery = Rc::new(RefCell::new(Battery { used_mah: 0 }));
    let motors = Consumer { name: "мотори", battery: Rc::clone(&battery) };
    let camera = Consumer { name: "камера", battery: Rc::clone(&battery) };
    println!("власників батареї: {}", Rc::strong_count(&battery));
    motors.draw(450);
    camera.draw(30);
    println!("витрачено: {:?}", battery.borrow());

    println!("=== Weak ===");
    let drone = Rc::new(Drone { name: "Дрон-7".to_string() });
    let link = GroundLink { drone: Rc::downgrade(&drone) };
    println!("{}", link.status());
    drop(drone);
    println!("{}", link.status());

    println!("=== Cell ===");
    let gyro = Gyro { reads: Cell::new(0) }; // без mut!
    gyro.read();
    gyro.read();
    println!("гіроскоп прочитано {} рази", gyro.reads.get());

    println!("=== RefCell: порушення правил - паніка під час роботи ===");
    let log = RefCell::new(vec![1, 2]);
    let reader = log.borrow();
    println!("try_borrow_mut поки є читач: {:?}", log.try_borrow_mut().is_ok());
    drop(reader);
    println!("після drop(reader): {:?}", log.try_borrow_mut().is_ok());
}

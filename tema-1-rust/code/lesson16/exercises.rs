// Урок 16. Вправи: час життя, Box, Rc, Weak, Cell, RefCell.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises
#![allow(unused)]

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

// Вправа 1 (★): найдовше ім'я зі списку. Результат живе стільки, скільки рядки, а не зріз.
// longest_name(&["Alpha", "Bravo-2", "C"]) == Some("Bravo-2"); при однаковій довжині - перше.
fn longest_name<'a>(names: &[&'a str]) -> Option<&'a str> {
    // TODO
    None
}

// Вправа 2 (★★): ітератор по полях рядка через кому, що позичає рядок (без копіювання).
// Fields::new("A,B,,C") видає "A", "B", "", "C", потім None. Порожній рядок - одне порожнє поле "".
// Підказка: зберігай залишок у rest: Option<&'a str>; split_once(',') ділить на (до, після).
struct Fields<'a> {
    rest: Option<&'a str>,
}

impl<'a> Fields<'a> {
    fn new(line: &'a str) -> Self {
        Fields { rest: Some(line) }
    }
}

impl<'a> Iterator for Fields<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        // TODO
        None
    }
}

// Вправа 3 (★★): рекурсивна місія. Порахуй кількість точок з урахуванням повторів
// і загальну тривалість: Waypoint - 10 с, Hover(s) - s секунд, Repeat(n, m) - n разів m.
enum Mission {
    Waypoint,
    Hover(u32),
    Sequence(Vec<Mission>),
    Repeat(u32, Box<Mission>),
}

fn count_waypoints(m: &Mission) -> u32 {
    // TODO
    0
}

fn duration_s(m: &Mission) -> u32 {
    // TODO
    0
}

// Вправа 4 (★): Rc. Створи двох "власників" налаштувань: поверни дві копії Rc на ту саму Config.
// Після виклику Rc::strong_count(&cfg) має бути 3 (оригінал + дві копії).
struct Config {
    max_alt_m: u32,
}

fn share_twice(cfg: &Rc<Config>) -> (Rc<Config>, Rc<Config>) {
    // TODO: Rc::clone
    (Rc::new(Config { max_alt_m: 0 }), Rc::new(Config { max_alt_m: 0 }))
}

// Вправа 5 (★): Cell. Датчик рахує свої читання, хоча read приймає &self (не &mut self).
struct Sensor {
    value: f32,
    reads: Cell<u32>,
}

impl Sensor {
    fn read(&self) -> f32 {
        // TODO: збільшити reads
        self.value
    }
}

// Вправа 6 (★★): RefCell. Журнал, у який можна писати через &self.
// log додає рядок, count - скільки записів, last - копія останнього запису.
struct Logger {
    lines: RefCell<Vec<String>>,
}

impl Logger {
    fn log(&self, msg: &str) {
        // TODO: self.lines.borrow_mut()...
    }

    fn count(&self) -> usize {
        // TODO
        0
    }

    fn last(&self) -> Option<String> {
        // TODO
        None
    }
}

// Вправа 7 (★★): Rc<RefCell>. Кілька споживачів спільної батареї.
// draw зменшує remaining_mah (не нижче 0) і повертає, скільки реально видано.
struct Battery {
    remaining_mah: u32,
}

fn draw(battery: &Rc<RefCell<Battery>>, mah: u32) -> u32 {
    // TODO
    0
}

// Вправа 8 (★★★): Weak. Ланка зв'язку знає про дрон, але не тримає його живим.
// drone_name - ім'я дрона, якщо він ще існує, інакше None.
struct Drone {
    name: String,
}

struct Link {
    drone: Weak<Drone>,
}

impl Link {
    fn new(drone: &Rc<Drone>) -> Self {
        // TODO: Rc::downgrade
        Link { drone: Weak::new() }
    }

    fn drone_name(&self) -> Option<String> {
        // TODO: self.drone.upgrade()
        None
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

    let longest;
    {
        let names = vec!["Alpha", "Bravo-2", "Charlie", "C"];
        longest = longest_name(&names); // вектор names зникне, а рядки - 'static
    }
    check(longest == Some("Bravo-2"), "longest_name: перше з найдовших");
    check(longest_name(&[]).is_none(), "longest_name([]) == None");

    let f: Vec<&str> = Fields::new("A,B,,C").collect();
    check(f == ["A", "B", "", "C"], "Fields(\"A,B,,C\")");
    check(Fields::new("").collect::<Vec<_>>() == [""], "Fields(\"\") == [\"\"]");
    let gga = String::from("$GPGGA,123519,4807.038,N");
    check(Fields::new(&gga).nth(2) == Some("4807.038"), "Fields(GGA).nth(2) == широта");

    let m = Mission::Sequence(vec![
        Mission::Waypoint,
        Mission::Repeat(3, Box::new(Mission::Sequence(vec![Mission::Waypoint, Mission::Hover(5)]))),
        Mission::Waypoint,
    ]);
    check(count_waypoints(&m) == 5, "count_waypoints == 1 + 3 * 1 + 1 = 5");
    check(duration_s(&m) == 65, "duration_s == 10 + 3 * (10 + 5) + 10 = 65");

    let cfg = Rc::new(Config { max_alt_m: 120 });
    let (a, b) = share_twice(&cfg);
    check(Rc::strong_count(&cfg) == 3, "share_twice: strong_count == 3");
    check(Rc::ptr_eq(&a, &cfg) && Rc::ptr_eq(&b, &cfg), "share_twice: ті самі налаштування");

    let s = Sensor { value: 1.5, reads: Cell::new(0) };
    s.read();
    s.read();
    check(s.reads.get() == 2, "Sensor: 2 читання");

    let logger = Logger { lines: RefCell::new(Vec::new()) };
    check(logger.last().is_none(), "Logger: порожній");
    logger.log("ARM");
    logger.log("TAKEOFF");
    check(logger.count() == 2, "Logger: 2 записи");
    check(logger.last().as_deref() == Some("TAKEOFF"), "Logger: останній TAKEOFF");

    let bat = Rc::new(RefCell::new(Battery { remaining_mah: 500 }));
    let motors = Rc::clone(&bat);
    check(draw(&motors, 300) == 300, "draw(300) з 500 -> 300");
    check(draw(&bat, 300) == 200, "draw(300) з 200 -> 200");
    check(bat.borrow().remaining_mah == 0, "батарея порожня");

    let drone = Rc::new(Drone { name: "Дрон-7".to_string() });
    let link = Link::new(&drone);
    check(link.drone_name().as_deref() == Some("Дрон-7"), "Link: дрон живий");
    check(Rc::strong_count(&drone) == 1, "Link не збільшує strong_count");
    drop(drone);
    check(link.drone_name().is_none(), "Link: після drop - None");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

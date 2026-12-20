// Урок 15. Розв'язки вправ: замикання, ітератори, колекції.
// Правило уроку: БЕЗ ручних циклів for/while - лише методи ітераторів (крім вправи 9).
// Збірка: rustc --edition 2024 exercises.rs && ./exercises

use std::collections::HashMap;

// Вправа 1 (★): скільки банок мають напругу нижче threshold. Підказка: iter().filter(..).count()
fn count_low(cells: &[f64], threshold: f64) -> usize {
    cells.iter().filter(|&&c| c < threshold).count()
}

// Вправа 2 (★): середнє значення або None для порожнього зрізу. Підказка: iter().sum::<f64>()
fn average(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

// Вправа 3 (★): помножити всі значення НА МІСЦІ на k. Підказка: iter_mut().for_each(|v| ...)
fn scale_all(values: &mut [f32], k: f32) {
    values.iter_mut().for_each(|v| *v *= k);
}

// Вправа 4 (★★): контрольна сума XOR усіх байтів одним виразом. Підказка: bytes().fold(0, |acc, b| ...)
fn checksum(text: &str) -> u8 {
    text.bytes().fold(0, |acc, b| acc ^ b)
}

// Вправа 5 (★★): довжина маршруту - сума відстаней між сусідніми точками.
// Підказка: points.windows(2).map(|w| ...).sum()
fn route_length(points: &[(f64, f64)]) -> f64 {
    points
        .windows(2)
        .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
        .sum()
}

// Вправа 6 (★★): розібрати рядок "1200,1350,err,1410" у числа, ПРОПУСКАЮЧИ те, що не розбирається.
// Підказка: split(',').filter_map(|s| s.trim().parse().ok()).collect()
fn parse_rpm_list(line: &str) -> Vec<u16> {
    line.split(',').filter_map(|s| s.trim().parse().ok()).collect()
}

// Вправа 7 (★★): номер (з 1) першої банки, напруга якої нижче 3.3 В (аварійна). Немає - None.
// Підказка: position повертає індекс з 0.
fn first_critical_cell(cells: &[f64]) -> Option<usize> {
    cells.iter().position(|&v| v < 3.3).map(|i| i + 1)
}

// Вправа 8 (★★): повернути замикання, яке обмежує значення діапазоном [low, high].
// let clamp_throttle = make_clamp(1000, 2000); clamp_throttle(2300) == 2000.
fn make_clamp(low: i32, high: i32) -> impl Fn(i32) -> i32 {
    move |x| x.clamp(low, high)
}

// Вправа 9 (★★): викликати дію action рівно n разів (тут можна цикл).
// FnMut - бо дія змінює щось зовні (лічильник у тесті).
fn repeat<F: FnMut()>(n: u32, mut action: F) {
    for _ in 0..n {
        action();
    }
}

// Вправа 10 (★★★): власний ітератор точок обльоту по колу: n точок на колі радіуса r навколо (0, 0).
// Точка k: (r * cos(2πk/n), r * sin(2πk/n)), k = 0..n. Після n точок - None.
// Тоді for p in Orbit::new(100.0, 4) {...} і Orbit::new(...).count() працюють самі.
struct Orbit {
    radius: f64,
    n: u32,
    k: u32,
}

impl Orbit {
    fn new(radius: f64, n: u32) -> Self {
        Self { radius, n, k: 0 }
    }
}

impl Iterator for Orbit {
    type Item = (f64, f64);
    fn next(&mut self) -> Option<(f64, f64)> {
        if self.k >= self.n {
            return None;
        }
        let angle = 2.0 * std::f64::consts::PI * self.k as f64 / self.n as f64;
        self.k += 1;
        Some((self.radius * angle.cos(), self.radius * angle.sin()))
    }
}

// Вправа 11 (★★★): скільки разів зустрічається кожен режим у журналі.
// Підказка: *map.entry(mode).or_insert(0) += 1 (тут можна цикл for або fold)
fn count_modes<'a>(log: &[&'a str]) -> HashMap<&'a str, u32> {
    log.iter().fold(HashMap::new(), |mut map, &mode| {
        *map.entry(mode).or_insert(0) += 1;
        map
    })
}

// Вправа 12 (★★★): рядок для лога: значення через кому з 1 знаком після коми.
// format_list(&[1.0, 2.25, 3.5]) == "1.0, 2.2, 3.5". Підказка: map(|v| format!(..)).collect::<Vec<_>>().join(", ")
fn format_list(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{v:.1}"))
        .collect::<Vec<_>>()
        .join(", ")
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

    let cells = [4.1, 3.6, 3.75, 3.2];
    check(count_low(&cells, 3.7) == 2, "count_low(.., 3.7) == 2");
    check(count_low(&[], 3.7) == 0, "count_low([]) == 0");

    check(average(&[10.0, 20.0, 30.0]) == Some(20.0), "average([10, 20, 30]) == 20");
    check(average(&[]).is_none(), "average([]) == None");

    let mut thr = [0.5, 1.0];
    scale_all(&mut thr, 2.0);
    check(thr == [1.0, 2.0], "scale_all([0.5, 1.0], 2) -> [1, 2]");

    check(checksum("") == 0 && checksum("AB") == 65 ^ 66, "checksum(\"\"), checksum(\"AB\")");
    check(checksum("ALT=120.5;BAT=50;GPS=1") == 107, "checksum(кадр) == 107");

    check(route_length(&[(0.0, 0.0), (3.0, 4.0), (3.0, 10.0)]) == 11.0, "route_length == 5 + 6 = 11");
    check(route_length(&[(1.0, 1.0)]) == 0.0, "route_length(1 точка) == 0");

    check(parse_rpm_list("1200,1350,err,1410") == [1200, 1350, 1410], "parse_rpm_list пропускає err");
    check(parse_rpm_list(" 5, 6 ,,x") == [5, 6], "parse_rpm_list з пробілами і порожніми");
    check(parse_rpm_list("").is_empty(), "parse_rpm_list(\"\") == []");

    check(first_critical_cell(&[4.1, 3.4, 3.2, 3.1]) == Some(3), "first_critical_cell == Some(3)");
    check(first_critical_cell(&[4.1, 4.0]).is_none(), "first_critical_cell == None");

    let clamp_throttle = make_clamp(1000, 2000);
    check(clamp_throttle(1500) == 1500 && clamp_throttle(2300) == 2000 && clamp_throttle(-5) == 1000, "make_clamp(1000, 2000)");

    let mut beeps = 0;
    repeat(3, || beeps += 1);
    check(beeps == 3, "repeat(3, ..) викликав дію 3 рази");
    repeat(0, || beeps += 1);
    check(beeps == 3, "repeat(0, ..) не викликав нічого");

    let pts: Vec<(f64, f64)> = Orbit::new(100.0, 4).collect();
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9;
    check(pts.len() == 4, "Orbit(100, 4) дає 4 точки");
    check(pts.len() == 4 && near(pts[0], (100.0, 0.0)) && near(pts[1], (0.0, 100.0)), "Orbit: (100, 0), (0, 100), ...");
    check(Orbit::new(10.0, 0).next().is_none(), "Orbit(n = 0) - порожній");

    let counts = count_modes(&["LOITER", "RTL", "LOITER", "LAND", "LOITER"]);
    check(counts.get("LOITER") == Some(&3) && counts.get("RTL") == Some(&1), "count_modes: LOITER 3, RTL 1");
    check(!counts.contains_key("FLIP") && counts.len() == 3, "count_modes: 3 різні режими");

    check(format_list(&[1.0, 2.25, 3.5]) == "1.0, 2.2, 3.5", "format_list([1, 2.25, 3.5])");
    check(format_list(&[]).is_empty(), "format_list([]) == \"\"");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

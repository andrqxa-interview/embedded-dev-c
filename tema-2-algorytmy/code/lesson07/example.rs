// Урок 7. Фільтрація сигналів датчиків.
// Збірка: rustc --edition 2024 example.rs && ./example

// ---------- Ковзне середнє: O(1) на значення завдяки поточній сумі ----------
const AVG_N: usize = 5;

#[derive(Default)]
struct MovingAvg {
    buf: [f32; AVG_N],
    head: usize,
    count: usize,
    sum: f32,
}

impl MovingAvg {
    fn add(&mut self, x: f32) -> f32 {
        if self.count == AVG_N {
            self.sum -= self.buf[self.head]; // найстаріше значення виходить з вікна
        } else {
            self.count += 1;
        }
        self.buf[self.head] = x; // нове записуємо на його місце
        self.sum += x;
        self.head = (self.head + 1) % AVG_N;
        self.sum / self.count as f32
    }
}

// ---------- Медіана: копія вікна + сортування вставками ----------
const MED_N: usize = 5;

#[derive(Default)]
struct MedianFilter {
    buf: [f32; MED_N],
    head: usize,
    count: usize,
}

impl MedianFilter {
    fn add(&mut self, x: f32) -> f32 {
        self.buf[self.head] = x;
        self.head = (self.head + 1) % MED_N;
        if self.count < MED_N {
            self.count += 1;
        }
        let mut tmp = self.buf; // копія: порядок у кільцевому буфері не чіпаємо
        // поки вікно не заповнене, дані лежать у перших count комірках - сортуємо лише їх
        let w = &mut tmp[..self.count];
        for i in 1..w.len() {
            let cur = w[i];
            let mut j = i;
            while j > 0 && w[j - 1] > cur {
                w[j] = w[j - 1];
                j -= 1;
            }
            w[j] = cur;
        }
        let mid = w.len() / 2;
        if w.len() % 2 == 1 {
            w[mid]
        } else {
            (w[mid - 1] + w[mid]) / 2.0
        }
    }
}

// ---------- Експоненційне згладжування: одна змінна пам'яті ----------
struct ExpSmoother {
    alpha: f32,         // 0..1: наскільки довіряємо новому виміру
    value: Option<f32>, // None - ще не було жодного виміру
}

impl ExpSmoother {
    fn new(alpha: f32) -> Self {
        ExpSmoother { alpha, value: None }
    }

    fn add(&mut self, x: f32) -> f32 {
        let v = match self.value {
            None => x, // перше значення беремо як є
            Some(prev) => self.alpha * x + (1.0 - self.alpha) * prev,
        };
        self.value = Some(v);
        v
    }
}

fn main() {
    // Висота з барометра, м: дрон висить на 50 м, на кроці 6 - глітч, з кроку 10 - набір висоти
    let raw: [f32; 15] = [
        50.2, 49.8, 50.5, 50.1, 49.7, 50.3, 95.0, 50.0, 49.9, 50.4, 52.1, 54.0, 55.8, 58.1, 60.0,
    ];

    let mut avg = MovingAvg::default();
    let mut med = MedianFilter::default();
    let mut ema = ExpSmoother::new(0.3);

    println!(" i   raw    avg5   med5   ema");
    for (i, &x) in raw.iter().enumerate() {
        let mark = if i == 6 { "   <- глітч" } else { "" };
        println!(
            "{i:2}{x:7.1}{:7.1}{:7.1}{:7.1}{mark}",
            avg.add(x),
            med.add(x),
            ema.add(x)
        );
    }
    println!(
        "\nПам'ять фільтрів: avg5 = {} байт, med5 = {} байт, ema = {} байт",
        size_of::<MovingAvg>(),
        size_of::<MedianFilter>(),
        size_of::<ExpSmoother>()
    );
}

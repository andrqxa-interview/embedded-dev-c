// Урок 7. Розв'язки вправ: фільтрація сигналів.
// Збірка: rustc --edition 2024 lesson07_exercises.rs && ./lesson07_exercises

// f32 має ~7 значущих цифр, тому допуск більший, ніж для f64
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

fn near_arr(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(&x, &y)| near(x, y))
}

// Вправа 1 (★★). Ковзне середнє за O(1): допиши MovingAvg::add.
// Поки вікно не заповнене - середнє з тих, що є (ділимо на count). Коли повне - найстаріше
// значення (buf[head]) віднімається від sum і замінюється новим. Цикл по вікну НЕ використовуй.
const AVG_N: usize = 3;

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
            self.sum -= self.buf[self.head];
        } else {
            self.count += 1;
        }
        self.buf[self.head] = x;
        self.sum += x;
        self.head = (self.head + 1) % AVG_N;
        self.sum / self.count as f32
    }
}

// Вправа 2 (★). Медіана вимірів (values.len() <= MEDIAN_MAX).
// Скопіюй values у локальний масив let mut tmp = [0.0f32; MEDIAN_MAX] (оригінал не змінюй!
// а він і не зміниться - values це &[f32]), відсортуй вставками перші n, візьми середній.
// Для парної кількості - середнє двох середніх. Для порожнього - 0.
const MEDIAN_MAX: usize = 32;

fn median(values: &[f32]) -> f32 {
    let n = values.len();
    if n == 0 {
        return 0.0;
    }
    let mut tmp = [0.0f32; MEDIAN_MAX];
    let w = &mut tmp[..n];
    w.copy_from_slice(values);
    for i in 1..n {
        let cur = w[i];
        let mut j = i;
        while j > 0 && w[j - 1] > cur {
            w[j] = w[j - 1];
            j -= 1;
        }
        w[j] = cur;
    }
    if n % 2 == 1 {
        w[n / 2]
    } else {
        (w[n / 2 - 1] + w[n / 2]) / 2.0
    }
}

// Вправа 3 (★★). Медіанний фільтр з вікном 3.
// out[i] = медіана(signal[i-1], signal[i], signal[i+1]). Перший і останній елементи
// залишай без змін (у них немає обох сусідів). out не коротший за signal.
// Підказка: signal.windows(3) дає всі трійки сусідів; median з вправи 2 вже є.
fn median_filter3(signal: &[f32], out: &mut [f32]) {
    out[..signal.len()].copy_from_slice(signal);
    for (i, w) in signal.windows(3).enumerate() {
        out[i + 1] = median(w);
    }
}

// Вправа 4 (★). Експоненційне згладжування.
// out[0] = signal[0]; out[i] = alpha * signal[i] + (1 - alpha) * out[i-1].
// Порожній сигнал - out не чіпай.
fn exp_smooth(signal: &[f32], alpha: f32, out: &mut [f32]) {
    let mut prev = None;
    for (o, &x) in out.iter_mut().zip(signal) {
        let v = match prev {
            None => x,
            Some(p) => alpha * x + (1.0 - alpha) * p,
        };
        *o = v;
        prev = Some(v);
    }
}

// Вправа 5 (★★★). Відкидання стрибків (глітчів).
// Перше значення вважаємо правильним (last_good). Якщо |x - last_good| > max_jump -
// це глітч: в out пиши last_good і НЕ оновлюй його. Інакше пиши x і last_good = x.
// Поверни кількість відкинутих значень.
fn reject_spikes(signal: &[f32], max_jump: f32, out: &mut [f32]) -> usize {
    let Some(&first) = signal.first() else { return 0 };
    let mut last_good = first;
    let mut rejected = 0;
    for (o, &x) in out.iter_mut().zip(signal) {
        if (x - last_good).abs() > max_jump {
            *o = last_good;
            rejected += 1;
        } else {
            *o = x;
            last_good = x;
        }
    }
    rejected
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

    let mut ma = MovingAvg::default();
    check(near(ma.add(10.0), 10.0), "1: перше значення -> 10");
    check(near(ma.add(20.0), 15.0), "1: (10+20)/2 = 15");
    check(near(ma.add(30.0), 20.0), "1: (10+20+30)/3 = 20");
    check(near(ma.add(40.0), 30.0), "1: вікно зсунулось: (20+30+40)/3 = 30");
    check(
        near(ma.add(0.0), 70.0 / 3.0) && near(ma.sum, 70.0),
        "1: сума вікна 30+40+0 = 70",
    );

    let m3 = [50.0, 50.0, 95.0, 50.0, 49.0];
    check(near(median(&[3.0, 1.0, 2.0]), 2.0), "2: непарна кількість");
    check(
        near(median(&[4.0, 1.0, 3.0, 2.0]), 2.5),
        "2: парна кількість -> середнє двох",
    );
    check(
        near(median(&m3), 50.0) && near(m3[2], 95.0),
        "2: викид 95 не впливає, оригінал цілий",
    );
    check(near(median(&[]), 0.0), "2: порожній -> 0");

    let mut out = [0.0f32; 8];
    median_filter3(&[50.0, 51.0, 99.0, 50.0, 52.0, 0.0, 51.0], &mut out);
    check(
        near_arr(&out[..7], &[50.0, 51.0, 51.0, 52.0, 50.0, 51.0, 51.0]),
        "3: глітчі 99 і 0 прибрано",
    );
    let mut out2 = [0.0f32; 2];
    median_filter3(&[7.0, 8.0], &mut out2);
    check(near_arr(&out2, &[7.0, 8.0]), "3: два елементи - без змін");

    exp_smooth(&[10.0, 20.0, 20.0], 0.5, &mut out);
    check(near_arr(&out[..3], &[10.0, 15.0, 17.5]), "4: alpha = 0.5");
    exp_smooth(&[10.0, 20.0, 30.0], 1.0, &mut out);
    check(
        near_arr(&out[..3], &[10.0, 20.0, 30.0]),
        "4: alpha = 1 - без згладжування",
    );
    out[0] = 123.0;
    exp_smooth(&[], 0.3, &mut out);
    check(near(out[0], 123.0), "4: порожній сигнал - out не чіпаємо");

    check(
        reject_spikes(&[50.0, 51.0, 95.0, 52.0, 53.0], 5.0, &mut out) == 1
            && near_arr(&out[..5], &[50.0, 51.0, 51.0, 52.0, 53.0]),
        "5: стрибок до 95 відкинуто",
    );
    check(
        reject_spikes(&[50.0, 90.0, 91.0, 52.0], 5.0, &mut out) == 2
            && near_arr(&out[..4], &[50.0, 50.0, 50.0, 52.0]),
        "5: last_good не оновлюється глітчем",
    );
    check(
        reject_spikes(&[10.0, 15.0, 20.0], 5.0, &mut out) == 0 && near_arr(&out[..3], &[10.0, 15.0, 20.0]),
        "5: рівно max_jump - не глітч",
    );
    check(reject_spikes(&[], 5.0, &mut out) == 0, "5: порожній сигнал -> 0");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

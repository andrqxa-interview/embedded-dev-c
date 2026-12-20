// Урок 17. Розв'язки вправ: потоки, Arc, Mutex, атомарні типи, канали.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

// Вправа 1 (★★): паралельна сума. Поділи data на parts шматків (chunks), порахуй кожен у своєму
// потоці всередині thread::scope і склади результати. parts >= 1.
// Підказка: chunk = data.len().div_ceil(parts).max(1); data.chunks(chunk)
fn parallel_sum(data: &[u64], parts: usize) -> u64 {
    let chunk = data.len().div_ceil(parts).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk)
            .map(|part| s.spawn(move || part.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

// Вправа 2 (★★): threads потоків, кожен per_thread разів збільшує спільний лічильник
// Arc<Mutex<u32>>. Поверни підсумок (має бути threads * per_thread).
fn count_with_mutex(threads: u32, per_thread: u32) -> u32 {
    let counter = Arc::new(Mutex::new(0));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    *counter.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    *counter.lock().unwrap()
}

// Вправа 3 (★): те саме, але з AtomicU32 і thread::scope (без Arc і без Mutex).
fn count_with_atomic(threads: u32, per_thread: u32) -> u32 {
    let counter = AtomicU32::new(0);
    thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                for _ in 0..per_thread {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    counter.into_inner()
}

// Вправа 4 (★★): спільна статистика. Кожен вектор з readings обробляє окремий потік:
// додає кожне значення в Stats (count += 1, max = максимум). Поверни підсумкову Stats.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Stats {
    count: u32,
    max: f32,
}

fn gather_stats(readings: Vec<Vec<f32>>) -> Stats {
    let stats = Arc::new(Mutex::new(Stats::default()));
    let handles: Vec<_> = readings
        .into_iter()
        .map(|values| {
            let stats = Arc::clone(&stats);
            thread::spawn(move || {
                for v in values {
                    let mut st = stats.lock().unwrap();
                    if st.count == 0 || v > st.max {
                        st.max = v;
                    }
                    st.count += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    *stats.lock().unwrap()
}

// Вправа 5 (★★★): канал. Для кожного датчика (ім'я, вимірювання) запусти потік, який рахує
// середнє і відправляє (ім'я, середнє) у канал. Збери всі відповіді і відсортуй за ім'ям.
// Не забудь drop(tx), інакше rx.iter() чекатиме вічно.
fn sensor_averages(sensors: Vec<(String, Vec<f32>)>) -> Vec<(String, f32)> {
    let (tx, rx) = mpsc::channel();
    for (name, values) in sensors {
        let tx = tx.clone();
        thread::spawn(move || {
            let avg = values.iter().sum::<f32>() / values.len() as f32;
            tx.send((name, avg)).unwrap();
        });
    }
    drop(tx);
    let mut result: Vec<_> = rx.iter().collect();
    result.sort_by(|a, b| a.0.cmp(&b.0));
    result
}

// Вправа 6 (★★): конвеєр з обмеженим каналом. Потік-виробник відправляє квадрати чисел 1..=n
// у mpsc::sync_channel(2) (не більше 2 повідомлень у черзі). Головний потік їх підсумовує.
fn pipeline_sum_of_squares(n: u64) -> u64 {
    let (tx, rx) = mpsc::sync_channel(2);
    let producer = thread::spawn(move || {
        for i in 1..=n {
            tx.send(i * i).unwrap();
        }
    });
    let sum = rx.iter().sum();
    producer.join().unwrap();
    sum
}

// Вправа 7 (★★): робочий цикл до сигналу зупинки. Кожні 5 мс збільшуй лічильник ітерацій,
// доки stop не стане true (load з Ordering::Acquire). Поверни кількість ітерацій.
fn worker_loop(stop: &AtomicBool) -> u32 {
    let mut iterations = 0;
    while !stop.load(Ordering::Acquire) {
        thread::sleep(Duration::from_millis(5));
        iterations += 1;
    }
    iterations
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

    let data: Vec<u64> = (1..=10_000).collect();
    check(parallel_sum(&data, 4) == 50_005_000, "parallel_sum(1..=10000, 4)");
    check(parallel_sum(&data, 3) == 50_005_000, "parallel_sum(.., 3) - нерівні шматки");
    check(parallel_sum(&[7], 8) == 7, "parallel_sum([7], 8) - потоків більше за дані");
    check(parallel_sum(&[], 2) == 0, "parallel_sum([]) == 0");

    check(count_with_mutex(8, 1000) == 8000, "count_with_mutex(8, 1000) == 8000");
    check(count_with_atomic(8, 1000) == 8000, "count_with_atomic(8, 1000) == 8000");

    let st = gather_stats(vec![vec![1.0, 5.0], vec![3.0], vec![9.5, 2.0, 0.0]]);
    check(st == Stats { count: 6, max: 9.5 }, "gather_stats: 6 значень, max 9.5");

    let avgs = sensor_averages(vec![
        ("imu".to_string(), vec![0.0, 0.5]),
        ("baro".to_string(), vec![1000.0, 1010.0]),
        ("gps".to_string(), vec![48.0]),
    ]);
    let expected = vec![("baro".to_string(), 1005.0), ("gps".to_string(), 48.0), ("imu".to_string(), 0.25)];
    check(avgs == expected, "sensor_averages: відсортовано за ім'ям");

    check(pipeline_sum_of_squares(10) == 385, "pipeline_sum_of_squares(10) == 385");
    check(pipeline_sum_of_squares(0) == 0, "pipeline_sum_of_squares(0) == 0");

    let stop = AtomicBool::new(false);
    let iterations = thread::scope(|s| {
        let h = s.spawn(|| worker_loop(&stop));
        thread::sleep(Duration::from_millis(40));
        stop.store(true, Ordering::Release);
        h.join().unwrap()
    });
    check(iterations >= 2, "worker_loop: працював, поки не зупинили");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

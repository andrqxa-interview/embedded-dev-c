// Урок 17. Потоки: thread, Arc, Mutex, атомарні типи, канали.
// Збірка: rustc --edition 2024 example.rs && ./example

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

#[derive(Debug, Default)]
struct Telemetry {
    altitude_m: f32,
    battery_pct: u8,
}

fn main() {
    println!("=== spawn і join ===");
    let handle = thread::spawn(|| {
        thread::sleep(Duration::from_millis(20));
        42 // результат потоку
    });
    println!("головний потік працює далі...");
    println!("потік повернув {}", handle.join().unwrap());

    println!("=== thread::scope: позичити дані без Arc ===");
    let samples: Vec<u32> = (1..=1000).collect();
    let (left, right) = samples.split_at(samples.len() / 2);
    let total = thread::scope(|s| {
        let a = s.spawn(|| left.iter().sum::<u32>());
        let b = s.spawn(|| right.iter().sum::<u32>());
        a.join().unwrap() + b.join().unwrap()
    });
    println!("сума 1..=1000 у двох потоках: {total}");

    println!("=== Arc<Mutex>: спільна телеметрія ===");
    let telemetry = Arc::new(Mutex::new(Telemetry::default()));
    let mut workers = Vec::new();
    for i in 1..=3u8 {
        let t = Arc::clone(&telemetry);
        workers.push(thread::spawn(move || {
            let mut data = t.lock().unwrap(); // замок знімається, коли data зникає
            data.altitude_m += 10.0;
            data.battery_pct = 100 - i;
        }));
    }
    for w in workers {
        w.join().unwrap();
    }
    let t = telemetry.lock().unwrap();
    println!("висота {} м (3 потоки по +10)", t.altitude_m);
    drop(t);

    println!("=== AtomicU32: лічильник без замка ===");
    let packets = AtomicU32::new(0); // у scope навіть Arc не потрібен
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1000 {
                    packets.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("пакетів: {}", packets.load(Ordering::Relaxed));

    println!("=== Канал: датчики -> контролер ===");
    let (tx, rx) = mpsc::channel::<(&str, f32)>();
    for (name, value) in [("baro", 1013.2), ("gps", 48.1), ("imu", 0.02)] {
        let tx = tx.clone();
        thread::spawn(move || tx.send((name, value)).unwrap());
    }
    drop(tx); // інакше rx чекатиме ще одного відправника вічно
    let mut got: Vec<_> = rx.iter().collect(); // до закриття каналу
    got.sort_by(|a, b| a.0.cmp(b.0)); // порядок прибуття випадковий
    println!("{got:?}");

    println!("=== AtomicBool: зупинити потік ===");
    let stop = Arc::new(AtomicBool::new(false));
    let stop2 = Arc::clone(&stop);
    let heartbeat = thread::spawn(move || {
        let mut beats = 0;
        while !stop2.load(Ordering::Acquire) {
            beats += 1;
            thread::sleep(Duration::from_millis(10));
        }
        beats
    });
    thread::sleep(Duration::from_millis(55));
    stop.store(true, Ordering::Release);
    let beats = heartbeat.join().unwrap();
    println!("heartbeat зупинено, ударів: {}", if beats >= 3 { "3 або більше" } else { "менше 3" });
}

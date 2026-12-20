// Тема 4, урок 1. Вправи: канал телеметрії, час польоту, втрата зв'язку.
// РОЗВ'ЯЗОК для викладача — усі перевірки мають бути [OK].
// Збірка (MAVLink не потрібен): rustc --edition 2024 lesson01_exercises.rs && ./lesson01_exercises
// Заміни кожне TODO своїм кодом і запускай, поки всі рядки не стануть [OK].

/// Потік MAVLink-повідомлень: розмір одного пакета в байтах і скільки разів на секунду.
struct MessageStream {
    name: &'static str,
    packet_bytes: u32,
    rate_hz: f64,
}

// Вправа 1 (★): скільки байтів за секунду займає один потік?
// GLOBAL_POSITION_INT (40 Б) 5 разів на секунду = 200 Б/с.
fn bytes_per_second(s: &MessageStream) -> f64 {
    f64::from(s.packet_bytes) * s.rate_hz
}

// Вправа 2 (★): скільки байтів за секунду пропускає UART зі швидкістю baud?
// Формат 8N1: на кожен байт 10 бітів (старт + 8 даних + стоп), тема 3, урок 9.
fn link_capacity_bytes(baud: u32) -> f64 {
    f64::from(baud) / 10.0
}

// Вправа 3 (★★): на скільки відсотків завантажено канал усіма потоками?
// Порожній список — 0 %. baud == 0 — None (помилка налаштування).
// Підказка: streams.iter().map(bytes_per_second).sum::<f64>().
fn link_load_percent(streams: &[MessageStream], baud: u32) -> Option<f64> {
    if baud == 0 {
        return None;
    }
    let total: f64 = streams.iter().map(bytes_per_second).sum();
    Some(total / link_capacity_bytes(baud) * 100.0)
}

// Вправа 4 (★★): скільки ХВИЛИН дрон може висіти: батарея capacity_mah мА*год,
// струм current_a А, у запасі лишаємо reserve_percent %.
// (ємність * (1 - запас/100)) / 1000 = А*год;  А*год / струм = год;  * 60 = хв.
// Струм <= 0 — повернути 0.
fn flight_time_min(capacity_mah: f64, current_a: f64, reserve_percent: f64) -> f64 {
    if current_a <= 0.0 {
        return 0.0;
    }
    let usable_ah = capacity_mah * (1.0 - reserve_percent / 100.0) / 1000.0;
    usable_ah / current_a * 60.0
}

// Вправа 5 (★★★): чи втрачено зв'язок? times_s — моменти (с), коли приходив HEARTBEAT,
// у порядку зростання. Втрачено, якщо останній HEARTBEAT був БІЛЬШЕ ніж timeout_s
// секунд тому, або HEARTBEAT не було взагалі. Підказка: times_s.last() дає Option.
fn link_lost(times_s: &[f64], now_s: f64, timeout_s: f64) -> bool {
    match times_s.last() {
        Some(last) => now_s - last > timeout_s,
        None => true,
    }
}

fn near(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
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

    let pos = MessageStream { name: "GLOBAL_POSITION_INT", packet_bytes: 40, rate_hz: 5.0 };
    let hb = MessageStream { name: "HEARTBEAT", packet_bytes: 21, rate_hz: 1.0 };
    check(near(bytes_per_second(&pos), 200.0, 0.01), &format!("1: {} 40 Б x 5 Гц = 200 Б/с", pos.name));
    check(near(bytes_per_second(&hb), 21.0, 0.01), &format!("1: {} 21 Б x 1 Гц = 21 Б/с", hb.name));

    check(near(link_capacity_bytes(57600), 5760.0, 0.01), "2: 57600 бод = 5760 Б/с");
    check(near(link_capacity_bytes(921600), 92160.0, 0.01), "2: 921600 бод = 92160 Б/с");
    check(near(link_capacity_bytes(0), 0.0, 0.01), "2: 0 бод = 0");

    let streams = [
        MessageStream { name: "GLOBAL_POSITION_INT", packet_bytes: 40, rate_hz: 5.0 },
        MessageStream { name: "SYS_STATUS", packet_bytes: 43, rate_hz: 2.0 },
        MessageStream { name: "HEARTBEAT", packet_bytes: 21, rate_hz: 1.0 },
        MessageStream { name: "ATTITUDE", packet_bytes: 40, rate_hz: 10.0 },
    ];
    // 200 + 86 + 21 + 400 = 707 Б/с із 5760 = 12.27 %
    check(link_load_percent(&streams, 57600).is_some_and(|p| near(p, 12.27, 0.01)), "3: 4 потоки на 57600 бод = 12.27 %");
    check(link_load_percent(&[], 57600) == Some(0.0), "3: порожній список = 0 %");
    check(link_load_percent(&streams, 0).is_none(), "3: baud 0 -> None");

    check(near(flight_time_min(5000.0, 15.0, 20.0), 16.0, 0.01), "4: 5000 мА*год, 15 А, запас 20 % -> 16 хв");
    check(near(flight_time_min(5000.0, 0.0, 20.0), 0.0, 0.01), "4: струм 0 -> 0");

    let t = [1.0, 2.0, 3.0, 4.1];
    check(!link_lost(&t, 5.0, 3.0), "5: останній HEARTBEAT 0.9 с тому — зв'язок є");
    check(link_lost(&t, 8.0, 3.0), "5: останній 3.9 с тому — втрачено");
    check(link_lost(&[], 1.0, 3.0), "5: HEARTBEAT не було — втрачено");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

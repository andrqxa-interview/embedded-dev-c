// Урок 5. Умови: передпольотна перевірка і режими польоту.
// Збірка: rustc --edition 2024 example.rs && ./example

// Режими польоту. enum - тип, значення якого - один із перелічених варіантів (детально - в уроці 9)
#[allow(dead_code)] // у прикладі використовуємо не всі варіанти
#[derive(Debug, Clone, Copy, PartialEq)]
enum FlightMode {
    Stabilize,
    Loiter,
    Rtl,
    Land,
}

fn main() {
    let battery = 45; // заряд, %
    let satellites = 9; // кількість супутників GPS
    let armed = true; // мотори заармлені
    let altitude = 132.0; // висота, м

    println!("=== Батарея ===");
    if battery >= 50 {
        println!("Заряд {battery}%: OK");
    } else if battery >= 20 {
        println!("Заряд {battery}%: LOW - час повертатися");
    } else {
        println!("Заряд {battery}%: CRITICAL - посадка!");
    }

    println!("=== Готовність до зльоту ===");
    let gps_ok = satellites >= 6;
    if armed && gps_ok && battery >= 30 {
        println!("Можна злітати");
    } else {
        println!("Зліт заборонено");
    }
    if !gps_ok || battery < 30 {
        println!("Попередження: перевір GPS і батарею");
    }

    println!("=== Геозона ===");
    const MAX_ALT: f64 = 120.0;
    if altitude > MAX_ALT {
        println!("Висота {altitude:.1} м перевищує ліміт {MAX_ALT:.1} м на {:.1} м", altitude - MAX_ALT);
    }

    println!("=== Режим (match) ===");
    let mode = FlightMode::Rtl;
    match mode {
        FlightMode::Stabilize => println!("STABILIZE: ручне керування"),
        FlightMode::Loiter => println!("LOITER: утримання позиції"),
        FlightMode::Rtl => println!("RTL: повернення додому"),
        FlightMode::Land => println!("LAND: посадка"),
    }

    println!("=== if як вираз ===");
    let gps_text = if gps_ok { "fix" } else { "немає" };
    println!("GPS: {gps_text}");

    println!("=== match з діапазонами ===");
    let level = match battery {
        50..=100 => "OK",
        20..=49 => "LOW",
        0..=19 => "CRITICAL",
        _ => "INVALID", // усе інше: від'ємні та > 100
    };
    println!("Рівень заряду: {level}");

    println!("=== Option: значення може бути відсутнім ===");
    let home_distance: Option<f64> = None; // GPS ще не знайшов "дім"
    match home_distance {
        Some(d) => println!("До дому {d:.0} м"),
        None => println!("Точка дому ще не встановлена"),
    }
    let last_rssi: Option<i32> = Some(-67);
    if let Some(rssi) = last_rssi {
        println!("Останній RSSI: {rssi} дБм");
    }
}

// Тема 4, урок 5. Вправи: висоти, точки, маска SET_POSITION_TARGET, час місії.
// РОЗВ'ЯЗОК для викладача — усі перевірки мають бути [OK].
// Збірка: rustc --edition 2024 lesson05_exercises.rs && ./lesson05_exercises

const EARTH_RADIUS_M: f64 = 6_371_000.0;

#[derive(Debug, Clone, Copy)]
struct LatLon {
    lat_deg: f64,
    lon_deg: f64,
}

// Вправа 1 (★): висота над морем (AMSL) з висоти над домом, і навпаки.
// Дім на 180 м AMSL, хочемо 15 м над домом -> 195 м AMSL.
fn to_amsl(home_amsl_m: f64, relative_m: f64) -> f64 {
    home_amsl_m + relative_m
}

fn to_relative(home_amsl_m: f64, amsl_m: f64) -> f64 {
    amsl_m - home_amsl_m
}

// Вправа 2 (★): чи набрали висоту? Так, якщо current >= 95 % від target. target <= 0 — false.
fn altitude_reached(current_m: f64, target_m: f64) -> bool {
    target_m > 0.0 && current_m >= 0.95 * target_m
}

// Вправа 3 (★★): SET_POSITION_TARGET_GLOBAL_INT, поле type_mask: біт = 1 означає «ІГНОРУВАТИ».
//   біт 0,1,2 — позиція x,y,z;  3,4,5 — швидкість;  6,7,8 — прискорення;
//   біт 9 — «сила замість прискорення»; біт 10 — yaw; біт 11 — yaw_rate.
// Побудуй маску «лише позиція»: ігнорувати швидкість, прискорення, yaw і yaw_rate
// (біти 3..=8, 10, 11), біт 9 НЕ ставити. Підказка: 1 << n.
fn position_only_mask() -> u16 {
    let mut mask = 0;
    for bit in 3..=8 {
        mask |= 1 << bit;
    }
    mask | (1 << 10) | (1 << 11)
}

// Вправа 4 (★★): зсунути точку на north_m на північ і east_m на схід (наближення плоскої Землі):
//   lat += (north / R) у градусах;   lon += (east / (R * cos(lat у радіанах))) у градусах.
// Підказка: f64::to_radians / to_degrees.
fn offset_m(origin: LatLon, north_m: f64, east_m: f64) -> LatLon {
    LatLon {
        lat_deg: origin.lat_deg + (north_m / EARTH_RADIUS_M).to_degrees(),
        lon_deg: origin.lon_deg + (east_m / (EARTH_RADIUS_M * origin.lat_deg.to_radians().cos())).to_degrees(),
    }
}

// Вправа 5 (★★): відстань між двома точками, м — формула гаверсинусів (тема 2, урок 9):
//   h = sin²(Δlat/2) + cos(lat1) * cos(lat2) * sin²(Δlon/2);   d = 2 * R * asin(sqrt(h))
fn distance_m(a: LatLon, b: LatLon) -> f64 {
    let (lat1, lat2) = (a.lat_deg.to_radians(), b.lat_deg.to_radians());
    let dlat = lat2 - lat1;
    let dlon = (b.lon_deg - a.lon_deg).to_radians();
    let h = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().asin()
}

// Вправа 6 (★★★): оцінка часу місії «зліт -> політ distance_m -> посадка», секунди:
// набір alt_m зі швидкістю climb, політ зі speed, зниження зі descent. Округли ВГОРУ (ceil).
// Будь-яка швидкість <= 0 — None.
fn mission_time_s(alt_m: f64, distance_m: f64, climb_m_s: f64, speed_m_s: f64, descent_m_s: f64) -> Option<u32> {
    if climb_m_s <= 0.0 || speed_m_s <= 0.0 || descent_m_s <= 0.0 {
        return None;
    }
    Some((alt_m / climb_m_s + distance_m / speed_m_s + alt_m / descent_m_s).ceil() as u32)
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

    check(near(to_amsl(180.0, 15.0), 195.0, 1e-9), "1: дім 180 м + 15 м -> 195 м AMSL");
    check(near(to_relative(180.0, 195.0), 15.0, 1e-9), "1: 195 м AMSL -> 15 м над домом");

    check(altitude_reached(9.6, 10.0), "2: 9.6 з 10 м — досягнуто (>= 95 %)");
    check(!altitude_reached(9.4, 10.0), "2: 9.4 з 10 м — ще ні");
    check(!altitude_reached(5.0, 0.0), "2: ціль 0 — некоректна");

    let m = position_only_mask();
    check(m == 0x0DF8, "3: маска «лише позиція» = 0x0DF8 (3576)");
    check(m & 0x7 == 0 && m & (1 << 9) == 0, "3: біти позиції і біт 9 — нулі");

    let home = LatLon { lat_deg: 50.4501, lon_deg: 30.5234 };
    let t = offset_m(home, 50.0, 30.0);
    check(
        near(t.lat_deg, 50.4505497, 1e-7) && near(t.lon_deg, 30.5238237, 1e-7),
        "4: 50 м пн, 30 м сх від Києва -> 50.4505497, 30.5238237",
    );
    check(near(distance_m(home, t), 58.31, 0.01), "5: відстань до неї 58.31 м");
    let lviv = LatLon { lat_deg: 49.8397, lon_deg: 24.0297 };
    check(near(distance_m(home, lviv) / 1000.0, 467.5, 0.5), "5: Київ — Львів ~467.5 км");
    check(near(distance_m(home, home), 0.0, 1e-9), "5: до самої себе — 0");

    check(mission_time_s(10.0, 100.0, 2.5, 10.0, 1.0) == Some(24), "6: 4 + 10 + 10 = 24 с");
    check(mission_time_s(15.0, 58.3, 2.5, 10.0, 1.5) == Some(22), "6: 6 + 5.83 + 10 = 21.83 -> 22 с");
    check(mission_time_s(10.0, 100.0, 2.5, 0.0, 1.0).is_none(), "6: швидкість 0 -> None");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

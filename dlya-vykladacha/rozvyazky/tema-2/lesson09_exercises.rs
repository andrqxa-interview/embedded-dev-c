// Урок 9. Розв'язки вправ: відстань, курс, швидкість, ETA.
// Збірка: rustc --edition 2024 lesson09_exercises.rs && ./lesson09_exercises

use std::f64::consts::PI;

fn near(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() < eps
}

const EARTH_RADIUS_M: f64 = 6_371_000.0;

#[derive(Clone, Copy)]
struct Vec2 {
    x: f64, // північ, м
    y: f64, // схід, м
}

#[derive(Clone, Copy)]
struct GeoPoint {
    lat: f64,
    lon: f64,
}

struct TrackPoint {
    pos: GeoPoint,
    time_s: f64,
}

// Вправа 1 (★). Відстань між двома точками в локальних метрах (північ, схід) - Піфагор.
fn distance_ne(a: Vec2, b: Vec2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    (dx * dx + dy * dy).sqrt()
}

// Вправа 2 (★★). Відстань за формулою гаверсинуса, м (радіус EARTH_RADIUS_M).
// h = sin²(d_lat/2) + cos(lat1)·cos(lat2)·sin²(d_lon/2);  d = 2R · atan2(√h, √(1−h)).
// Усі кути - у радіанах! (x.to_radians(), y.atan2(x), x.powi(2))
fn haversine(a: GeoPoint, b: GeoPoint) -> f64 {
    let lat1 = a.lat.to_radians();
    let lat2 = b.lat.to_radians();
    let d_lat = lat2 - lat1;
    let d_lon = (b.lon - a.lon).to_radians();
    let h = (d_lat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (d_lon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().atan2((1.0 - h).sqrt())
}

// Вправа 3 (★★). Курс з a на b у градусах, ЗАВЖДИ в діапазоні [0, 360).
// y = sin(d_lon)·cos(lat2);  x = cos(lat1)·sin(lat2) − sin(lat1)·cos(lat2)·cos(d_lon);
// курс = y.atan2(x) у градусах, потім rem_euclid(360.0).
fn bearing(a: GeoPoint, b: GeoPoint) -> f64 {
    let lat1 = a.lat.to_radians();
    let lat2 = b.lat.to_radians();
    let d_lon = (b.lon - a.lon).to_radians();
    let y = d_lon.sin() * lat2.cos();
    let x = lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * d_lon.cos();
    y.atan2(x).to_degrees().rem_euclid(360.0)
}

// Вправа 4 (★). Довжина маршруту - сума гаверсинусів між сусідніми точками.
// Менше двох точок - 0. Підказка: route.windows(2).
fn route_length(route: &[GeoPoint]) -> f64 {
    route.windows(2).map(|w| haversine(w[0], w[1])).sum()
}

// Вправа 5 (★★). Середня швидкість на треку, м/с = довжина треку / (час останньої − час першої).
// Якщо точок менше двох або тривалість <= 0 - поверни 0.
fn average_speed(track: &[TrackPoint]) -> f64 {
    let (Some(first), Some(last)) = (track.first(), track.last()) else {
        return 0.0;
    };
    let duration = last.time_s - first.time_s;
    if duration <= 0.0 {
        return 0.0;
    }
    let length: f64 = track.windows(2).map(|w| haversine(w[0].pos, w[1].pos)).sum();
    length / duration
}

// Вправа 6 (★★★). Скільки секунд лишилось до кінця маршруту.
// Дрон у точці pos, попереду точки route (по черзі). Залишок = відстань pos -> route[0]
// + сума відстаней між точками route. Час = залишок / speed_mps.
// Якщо speed_mps <= 0 - поверни None (не долетимо). Якщо маршрут порожній - Some(0.0).
fn eta_seconds(pos: GeoPoint, route: &[GeoPoint], speed_mps: f64) -> Option<f64> {
    if speed_mps <= 0.0 {
        return None;
    }
    let Some(&next) = route.first() else {
        return Some(0.0);
    };
    Some((haversine(pos, next) + route_length(route)) / speed_mps)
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
    let v = |x, y| Vec2 { x, y };
    let g = |lat, lon| GeoPoint { lat, lon };
    let tp = |lat, lon, time_s| TrackPoint {
        pos: GeoPoint { lat, lon },
        time_s,
    };

    check(
        near(distance_ne(v(0.0, 0.0), v(30.0, 40.0)), 50.0, 1e-9),
        "1: (0,0)-(30,40) = 50 м",
    );
    check(
        near(distance_ne(v(-10.0, 5.0), v(-10.0, 5.0)), 0.0, 1e-9),
        "1: та сама точка",
    );
    check(
        near(distance_ne(v(10.0, 10.0), v(-50.0, -70.0)), 100.0, 1e-9),
        "1: від'ємні координати",
    );

    let home = g(50.4501, 30.5234);
    let wp = g(50.4546, 30.5298);
    check(near(haversine(home, home), 0.0, 1e-6), "2: відстань до себе = 0");
    check(
        near(
            haversine(g(0.0, 0.0), g(1.0, 0.0)),
            EARTH_RADIUS_M * PI / 180.0,
            0.5,
        ),
        "2: 1 град по меридіану ≈ 111195 м",
    );
    check(
        near(haversine(home, g(49.8397, 24.0297)), 467_519.0, 50.0),
        "2: Київ - Львів ≈ 467.5 км",
    );
    check(
        haversine(home, wp) > 0.0 && near(haversine(home, wp), haversine(wp, home), 1e-9),
        "2: симетрія A->B = B->A",
    );

    check(
        near(bearing(home, g(50.46, 30.5234)), 0.0, 1e-6),
        "3: на північ = 0",
    );
    check(
        near(bearing(home, g(50.44, 30.5234)), 180.0, 1e-6),
        "3: на південь = 180",
    );
    check(
        near(bearing(g(0.0, 0.0), g(0.0, 1.0)), 90.0, 1e-6),
        "3: на схід = 90",
    );
    check(
        near(bearing(g(0.0, 0.0), g(0.0, -1.0)), 270.0, 1e-6),
        "3: на захід = 270 (не -90!)",
    );

    let route = [g(0.0, 0.0), g(1.0, 0.0), g(1.0, 0.0), g(2.0, 0.0)];
    check(
        near(route_length(&route), 2.0 * 111_194.9, 1.0),
        "4: два градуси по меридіану, повтор точки не заважає",
    );
    check(
        near(route_length(&[home]), 0.0, 1e-9) && near(route_length(&[]), 0.0, 1e-9),
        "4: 0 або 1 точка -> 0",
    );

    let track = [tp(0.0, 0.0, 100.0), tp(0.001, 0.0, 110.0), tp(0.002, 0.0, 120.0)];
    let same_time = [tp(0.0, 0.0, 5.0), tp(0.001, 0.0, 5.0)];
    check(
        near(average_speed(&track), 222.3898 / 20.0, 0.01),
        "5: ≈ 11.12 м/с",
    );
    check(near(average_speed(&track[..1]), 0.0, 1e-9), "5: одна точка -> 0");
    check(
        near(average_speed(&same_time), 0.0, 1e-9),
        "5: нульова тривалість -> 0",
    );

    let ahead = [g(0.001, 0.0), g(0.002, 0.0)];
    check(
        eta_seconds(g(0.0, 0.0), &ahead, 10.0).is_some_and(|t| near(t, 22.23898, 0.01)),
        "6: 222.4 м при 10 м/с ≈ 22.2 с",
    );
    check(
        eta_seconds(g(0.0, 0.0), &[], 10.0) == Some(0.0),
        "6: маршрут порожній -> Some(0)",
    );
    check(
        eta_seconds(g(0.0, 0.0), &ahead, 0.0).is_none(),
        "6: швидкість 0 -> None",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

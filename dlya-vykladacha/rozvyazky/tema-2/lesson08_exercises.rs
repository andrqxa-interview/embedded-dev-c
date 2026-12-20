// Урок 8. Розв'язки вправ: вектори, координати, широта і довгота.
// Збірка: rustc --edition 2024 lesson08_exercises.rs && ./lesson08_exercises

use std::f64::consts::PI;

fn near(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() < eps
}

const METERS_PER_DEG_LAT: f64 = 111_320.0;

#[derive(Clone, Copy, Debug)]
struct Vec2 {
    x: f64, // північ, м
    y: f64, // схід, м
}

#[derive(Clone, Copy, Debug)]
struct GeoPoint {
    lat: f64,
    lon: f64,
}

#[derive(Clone, Copy)]
struct Cell {
    row: usize, // росте на південь
    col: usize, // росте на схід
}

// Вправа 1 (★). Переведення градусів у радіани і назад. Використай PI
// (вбудовані to_radians/to_degrees не бери - напиши формулу сам).
fn deg_to_rad(deg: f64) -> f64 {
    deg * PI / 180.0
}

fn rad_to_deg(rad: f64) -> f64 {
    rad * 180.0 / PI
}

// Вправа 2 (★). Сума двох векторів і довжина вектора (теорема Піфагора, метод f64::sqrt).
fn vec_add(a: Vec2, b: Vec2) -> Vec2 {
    Vec2 {
        x: a.x + b.x,
        y: a.y + b.y,
    }
}

fn vec_length(a: Vec2) -> f64 {
    (a.x * a.x + a.y * a.y).sqrt()
}

// Вправа 3 (★★). Одиничний вектор того самого напрямку (довжина 1).
// Для нульового вектора поверни {0, 0} - ділити на нуль не можна.
fn vec_normalize(a: Vec2) -> Vec2 {
    let len = vec_length(a);
    if len == 0.0 {
        return Vec2 { x: 0.0, y: 0.0 };
    }
    Vec2 {
        x: a.x / len,
        y: a.y / len,
    }
}

// Вправа 4 (★★). Зсунути GPS-точку на north і east метрів.
// lat += north / 111320;  lon += east / (111320 * cos(lat у радіанах)).
// Від'ємні north/east - рух на південь/захід.
fn offset_meters(p: GeoPoint, north: f64, east: f64) -> GeoPoint {
    GeoPoint {
        lat: p.lat + north / METERS_PER_DEG_LAT,
        lon: p.lon + east / (METERS_PER_DEG_LAT * deg_to_rad(p.lat).cos()),
    }
}

// Вправа 5 (★★). Зворотна задача: на скільки метрів точка p на північ (x) і на схід (y)
// від home. Для довготи використовуй cos широти home.
fn to_north_east(home: GeoPoint, p: GeoPoint) -> Vec2 {
    Vec2 {
        x: (p.lat - home.lat) * METERS_PER_DEG_LAT,
        y: (p.lon - home.lon) * METERS_PER_DEG_LAT * deg_to_rad(home.lat).cos(),
    }
}

// Вправа 6 (★★★). Клітинка карти з уроку 6 -> GPS-точка її центру.
// origin - GPS центру клітинки (0, 0) (північно-західний кут карти), cell_size_m - розмір клітинки.
// Пам'ятай: row росте на ПІВДЕНЬ (north = -row * size), col - на СХІД (east = col * size).
// usize у f64 - через `as f64`.
fn cell_to_geo(origin: GeoPoint, cell_size_m: f64, c: Cell) -> GeoPoint {
    offset_meters(origin, -(c.row as f64) * cell_size_m, c.col as f64 * cell_size_m)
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

    check(near(deg_to_rad(180.0), PI, 1e-12), "1: 180 град = PI рад");
    check(near(deg_to_rad(-90.0), -PI / 2.0, 1e-12), "1: -90 град");
    check(near(rad_to_deg(PI / 4.0), 45.0, 1e-9), "1: PI/4 рад = 45 град");

    let s = vec_add(Vec2 { x: 1.5, y: -2.0 }, Vec2 { x: 0.5, y: 5.0 });
    check(
        near(s.x, 2.0, 1e-12) && near(s.y, 3.0, 1e-12),
        "2: {1.5,-2} + {0.5,5} = {2,3}",
    );
    check(
        near(vec_length(Vec2 { x: 3.0, y: 4.0 }), 5.0, 1e-12),
        "2: довжина {3,4} = 5",
    );
    check(
        near(vec_length(Vec2 { x: -6.0, y: -8.0 }), 10.0, 1e-12),
        "2: від'ємні компоненти",
    );
    check(
        near(vec_length(Vec2 { x: 0.0, y: 0.0 }), 0.0, 1e-12),
        "2: нульовий вектор",
    );

    let n = vec_normalize(Vec2 { x: 0.0, y: -7.0 });
    check(
        near(n.x, 0.0, 1e-12) && near(n.y, -1.0, 1e-12),
        "3: {0,-7} -> {0,-1} (на захід)",
    );
    let n2 = vec_normalize(Vec2 { x: 30.0, y: 40.0 });
    check(
        near(n2.x, 0.6, 1e-12) && near(n2.y, 0.8, 1e-12),
        "3: {30,40} -> {0.6,0.8}",
    );
    let z = vec_normalize(Vec2 { x: 0.0, y: 0.0 });
    check(
        near(z.x, 0.0, 1e-12) && near(z.y, 0.0, 1e-12),
        "3: нульовий -> {0,0}",
    );

    let home = GeoPoint {
        lat: 50.4501,
        lon: 30.5234,
    };
    let p = offset_meters(home, 1113.2, 0.0);
    check(
        near(p.lat, 50.4601, 1e-9) && near(p.lon, 30.5234, 1e-12),
        "4: 1113.2 м на північ = +0.01 град",
    );
    let eq = offset_meters(GeoPoint { lat: 0.0, lon: 10.0 }, 0.0, -111_320.0);
    check(
        near(eq.lon, 9.0, 1e-9),
        "4: на екваторі 111320 м на захід = -1 град",
    );
    let q = offset_meters(home, 0.0, 708.83);
    check(
        near(q.lon, 30.5334, 1e-5),
        "4: на широті Києва 708.83 м на схід ≈ +0.01 град",
    );

    let ne = to_north_east(home, offset_meters(home, -250.0, 400.0));
    check(
        near(ne.x, -250.0, 1e-6) && near(ne.y, 400.0, 1e-6),
        "5: туди і назад: -250 м, 400 м",
    );
    let zero = to_north_east(home, home);
    check(
        near(zero.x, 0.0, 1e-9) && near(zero.y, 0.0, 1e-9),
        "5: та сама точка -> 0, 0",
    );

    let c00 = cell_to_geo(home, 10.0, Cell { row: 0, col: 0 });
    check(
        near(c00.lat, home.lat, 1e-12) && near(c00.lon, home.lon, 1e-12),
        "6: клітинка (0,0) = origin",
    );
    let c30 = cell_to_geo(home, 10.0, Cell { row: 3, col: 0 });
    check(
        c30.lat < home.lat && near((home.lat - c30.lat) * METERS_PER_DEG_LAT, 30.0, 1e-6),
        "6: row = 3 -> на 30 м ПІВДЕННІШЕ",
    );
    let c05 = cell_to_geo(home, 10.0, Cell { row: 0, col: 5 });
    let east_m = (c05.lon - home.lon) * METERS_PER_DEG_LAT * (home.lat * PI / 180.0).cos();
    check(
        near(c05.lat, home.lat, 1e-12) && near(east_m, 50.0, 1e-6),
        "6: col = 5 -> на 50 м східніше",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

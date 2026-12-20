// Урок 8. Вектори та координатні системи, широта і довгота.
// Збірка: rustc --edition 2024 example.rs && ./example

use std::f64::consts::PI;
use std::ops::{Add, Mul, Sub};

const METERS_PER_DEG_LAT: f64 = 111_320.0; // метрів в одному градусі широти

// Вектор на площині. У системі NED: x - північ, y - схід.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, b: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + b.x,
            y: self.y + b.y,
        }
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, b: Vec2) -> Vec2 {
        Vec2 {
            x: self.x - b.x,
            y: self.y - b.y,
        }
    }
}

impl Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f64) -> Vec2 {
        Vec2 {
            x: self.x * k,
            y: self.y * k,
        }
    }
}

impl Vec2 {
    fn length(self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    fn normalize(self) -> Vec2 {
        let len = self.length();
        if len == 0.0 {
            return Vec2 { x: 0.0, y: 0.0 }; // нульовий вектор не має напрямку
        }
        Vec2 {
            x: self.x / len,
            y: self.y / len,
        }
    }
}

// Точка в системі NED (метри від точки старту)
struct Ned {
    north: f64,
    east: f64,
    down: f64, // УВАГА: вниз - додатне. Висота 30 м = down -30
}

#[derive(Clone, Copy)]
struct GeoPoint {
    lat: f64, // широта, градуси (+ північ)
    lon: f64, // довгота, градуси (+ схід)
}

fn deg_to_rad(deg: f64) -> f64 {
    deg * PI / 180.0
}

fn rad_to_deg(rad: f64) -> f64 {
    rad * 180.0 / PI
}

// Скільки метрів в одному градусі довготи на цій широті
fn meters_per_deg_lon(lat_deg: f64) -> f64 {
    METERS_PER_DEG_LAT * deg_to_rad(lat_deg).cos()
}

// Зсунути точку на north/east метрів (для відстаней до кількох км)
fn offset_meters(p: GeoPoint, north: f64, east: f64) -> GeoPoint {
    GeoPoint {
        lat: p.lat + north / METERS_PER_DEG_LAT,
        lon: p.lon + east / meters_per_deg_lon(p.lat),
    }
}

// Зворотне: на скільки метрів на північ (x) і схід (y) точка p від home
fn to_north_east(home: GeoPoint, p: GeoPoint) -> Vec2 {
    Vec2 {
        x: (p.lat - home.lat) * METERS_PER_DEG_LAT,
        y: (p.lon - home.lon) * meters_per_deg_lon(home.lat),
    }
}

fn main() {
    println!("=== Вектори (x = північ, y = схід), м ===");
    let wind = Vec2 { x: 3.0, y: 4.0 };
    let flight = Vec2 { x: 10.0, y: 0.0 };
    let ground = flight + wind;
    println!("Довжина вітру {{3, 4}}: {:.2} м/с", wind.length());
    println!("Політ + вітер: {{{:.2}, {:.2}}}", ground.x, ground.y);
    let dir = wind.normalize();
    println!(
        "Напрямок вітру (одиничний): {{{:.2}, {:.2}}}, довжина {:.2}",
        dir.x,
        dir.y,
        dir.length()
    );
    let wp1 = Vec2 { x: 100.0, y: 50.0 };
    let wp2 = Vec2 { x: 160.0, y: 130.0 };
    let d = wp2 - wp1;
    println!(
        "Від WP1 до WP2: {{{:.2}, {:.2}}}, відстань {:.2} м",
        d.x,
        d.y,
        d.length()
    );
    let half = wp1 + d * 0.5;
    println!("Середина відрізка: {{{:.2}, {:.2}}}", half.x, half.y);

    println!("\n=== NED ===");
    let hover = Ned {
        north: 20.0,
        east: -5.0,
        down: -30.0,
    };
    println!(
        "north={:.2} east={:.2} down={:.2} -> висота {:.2} м, на захід {:.2} м",
        hover.north, hover.east, hover.down, -hover.down, -hover.east
    );

    println!("\n=== Градуси і радіани ===");
    println!("90 град = {:.2} рад", deg_to_rad(90.0));
    println!("PI рад = {:.2} град", rad_to_deg(PI));
    println!("cos(60) без перетворення = {:.2} (це 60 РАДІАН!)", 60.0_f64.cos());
    println!("cos(60 град) = {:.2}", deg_to_rad(60.0).cos());
    println!("Вбудоване: 60.0_f64.to_radians() = {:.4}", 60.0_f64.to_radians());

    println!("\n=== Широта і довгота ===");
    let home = GeoPoint {
        lat: 50.450100,
        lon: 30.523400,
    };
    println!("Home: {:.6}, {:.6}", home.lat, home.lon);
    println!("1 град широти = {METERS_PER_DEG_LAT:.1} м");
    println!("1 град довготи на екваторі = {:.1} м", meters_per_deg_lon(0.0));
    println!(
        "1 град довготи на широті Home = {:.1} м",
        meters_per_deg_lon(home.lat)
    );

    let target = offset_meters(home, 100.0, 200.0);
    println!(
        "100 м на північ і 200 м на схід: {:.6}, {:.6}",
        target.lat, target.lon
    );
    let back = to_north_east(home, target);
    println!("Перевірка назад: north={:.2} м, east={:.2} м", back.x, back.y);

    // Чому координати - у f64: найменший крок f32 поблизу наших чисел
    let lat_f = home.lat as f32;
    let lat_step = lat_f.next_up() - lat_f;
    println!(
        "Крок f32 біля широти 50.45: {lat_step:.7} град = {:.2} м",
        lat_step as f64 * METERS_PER_DEG_LAT
    );
}

// Урок 9. Відстань між точками, швидкість, траєкторія.
// Збірка: rustc --edition 2024 example.rs && ./example

const EARTH_RADIUS_M: f64 = 6_371_000.0; // середній радіус Землі
const METERS_PER_DEG_LAT: f64 = 111_320.0;

#[derive(Clone, Copy)]
struct GeoPoint {
    lat: f64,
    lon: f64,
}

// Точка треку: координати + час від початку польоту
struct TrackPoint {
    pos: GeoPoint,
    time_s: f64,
}

// Пласке наближення: метри на північ і схід, далі Піфагор. Для відстаней до кількох км.
fn distance_flat(a: GeoPoint, b: GeoPoint) -> f64 {
    let north = (b.lat - a.lat) * METERS_PER_DEG_LAT;
    let east = (b.lon - a.lon) * METERS_PER_DEG_LAT * a.lat.to_radians().cos();
    (north * north + east * east).sqrt()
}

// Формула гаверсинуса: відстань по поверхні кулі
fn haversine(a: GeoPoint, b: GeoPoint) -> f64 {
    let lat1 = a.lat.to_radians();
    let lat2 = b.lat.to_radians();
    let d_lat = lat2 - lat1;
    let d_lon = (b.lon - a.lon).to_radians();
    let h = (d_lat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (d_lon / 2.0).sin().powi(2);
    let c = 2.0 * h.sqrt().atan2((1.0 - h).sqrt());
    EARTH_RADIUS_M * c
}

// Курс (азимут) з a на b: 0 = північ, 90 = схід, 180 = південь, 270 = захід
fn bearing(a: GeoPoint, b: GeoPoint) -> f64 {
    let lat1 = a.lat.to_radians();
    let lat2 = b.lat.to_radians();
    let d_lon = (b.lon - a.lon).to_radians();
    let y = d_lon.sin() * lat2.cos();
    let x = lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * d_lon.cos();
    y.atan2(x).to_degrees().rem_euclid(360.0) // з -180..180 у 0..360
}

// Довжина траєкторії = сума відстаней між сусідніми точками
fn track_length(track: &[TrackPoint]) -> f64 {
    track.windows(2).map(|w| haversine(w[0].pos, w[1].pos)).sum()
}

fn main() {
    let home = GeoPoint {
        lat: 50.450100,
        lon: 30.523400,
    };
    let wp = GeoPoint {
        lat: 50.454600,
        lon: 30.529800,
    };
    let lviv = GeoPoint {
        lat: 49.839700,
        lon: 24.029700,
    };

    println!("=== Відстань ===");
    println!(
        "Home -> WP:   пласка {:.1} м, гаверсинус {:.1} м",
        distance_flat(home, wp),
        haversine(home, wp)
    );
    println!(
        "Home -> Львів: пласка {:.1} км, гаверсинус {:.1} км",
        distance_flat(home, lviv) / 1000.0,
        haversine(home, lviv) / 1000.0
    );

    println!("\n=== Курс ===");
    println!("Home -> WP: {:.1} град", bearing(home, wp));
    println!("WP -> Home: {:.1} град", bearing(wp, home));
    println!("Home -> Львів: {:.1} град", bearing(home, lviv));
    println!(
        "Рівно на північ: {:.1} град",
        bearing(
            home,
            GeoPoint {
                lat: 50.46,
                lon: 30.5234
            }
        )
    );
    println!(
        "Остача: -90.0 % 360.0 = {}, (-90.0_f64).rem_euclid(360.0) = {}",
        -90.0 % 360.0,
        (-90.0_f64).rem_euclid(360.0)
    );

    println!("\n=== Трек польоту ===");
    let tp = |lat, lon, time_s| TrackPoint {
        pos: GeoPoint { lat, lon },
        time_s,
    };
    let track = [
        tp(50.450100, 30.523400, 0.0),
        tp(50.450900, 30.523400, 10.0),
        tp(50.451700, 30.524200, 20.0),
        tp(50.452500, 30.525600, 30.0),
        tp(50.453100, 30.527400, 40.0),
    ];
    for (i, w) in track.windows(2).enumerate() {
        let d = haversine(w[0].pos, w[1].pos);
        let dt = w[1].time_s - w[0].time_s;
        println!(
            "  відрізок {}: {d:.1} м за {dt:.1} с -> {:.1} м/с, курс {:.1} град",
            i + 1,
            d / dt,
            bearing(w[0].pos, w[1].pos)
        );
    }
    let (first, last) = (&track[0], &track[track.len() - 1]);
    let length = track_length(&track);
    let duration = last.time_s - first.time_s;
    let avg_speed = length / duration;
    println!("Довжина треку: {length:.1} м за {duration:.1} с");
    println!(
        "Середня швидкість: {avg_speed:.1} м/с = {:.1} км/год",
        avg_speed * 3.6
    );
    println!("Від старту по прямій: {:.1} м", haversine(first.pos, last.pos));

    println!("\n=== Час прибуття ===");
    let now = last.pos;
    let to_wp = haversine(now, wp);
    let eta = to_wp / avg_speed;
    println!(
        "До WP: {to_wp:.1} м, курс {:.1} град, ETA {eta:.1} с при {avg_speed:.1} м/с",
        bearing(now, wp)
    );
    println!("Ділення на нуль у f64: {to_wp:.1} / 0.0 = {}", to_wp / 0.0);
}

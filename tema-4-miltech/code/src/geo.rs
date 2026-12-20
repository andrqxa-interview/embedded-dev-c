//! Геометрія для навігації дрона (без MAVLink, лише std).
//!
//! Те, що ми вивели в темі 2 (уроки 8–9): відстань між GPS-точками (haversine),
//! зсув «на N метрів на північ / схід», перехід у локальні метри і назад,
//! перевірка «точка в колі / в полігоні». Використовують уроки 5, 6, 9 і проєкти.

/// Середній радіус Землі, м.
pub const EARTH_RADIUS_M: f64 = 6_371_000.0;

/// Точка на карті: широта і довгота в градусах.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LatLon {
    pub lat_deg: f64,
    pub lon_deg: f64,
}

/// Точка в локальній системі «від дому»: скільки метрів на північ і на схід.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PointM {
    pub north_m: f64,
    pub east_m: f64,
}

impl PointM {
    pub const fn new(north_m: f64, east_m: f64) -> Self {
        Self { north_m, east_m }
    }
}

/// Відстань між двома точками, м (формула гаверсинусів).
pub fn distance_m(a: LatLon, b: LatLon) -> f64 {
    let lat1 = a.lat_deg.to_radians();
    let lat2 = b.lat_deg.to_radians();
    let dlat = lat2 - lat1;
    let dlon = (b.lon_deg - a.lon_deg).to_radians();
    let h = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().asin()
}

/// Зсунути точку на `north_m` на північ і `east_m` на схід (наближення «плоскої Землі»).
pub fn offset_m(origin: LatLon, north_m: f64, east_m: f64) -> LatLon {
    LatLon {
        lat_deg: origin.lat_deg + (north_m / EARTH_RADIUS_M).to_degrees(),
        lon_deg: origin.lon_deg
            + (east_m / (EARTH_RADIUS_M * origin.lat_deg.to_radians().cos())).to_degrees(),
    }
}

/// Де точка `p` відносно `origin` у метрах.
pub fn to_local_m(origin: LatLon, p: LatLon) -> PointM {
    PointM {
        north_m: (p.lat_deg - origin.lat_deg).to_radians() * EARTH_RADIUS_M,
        east_m: (p.lon_deg - origin.lon_deg).to_radians()
            * EARTH_RADIUS_M
            * origin.lat_deg.to_radians().cos(),
    }
}

/// MAVLink передає координати цілими числами: градуси * 10^7 (з округленням, а не відкиданням).
pub fn deg_to_e7(deg: f64) -> i32 {
    (deg * 1e7).round() as i32
}

pub fn e7_to_deg(e7: i32) -> f64 {
    f64::from(e7) / 1e7
}

/// Точка в колі (межа — «всередині»).
pub fn in_circle(p: PointM, center: PointM, radius_m: f64) -> bool {
    let dn = p.north_m - center.north_m;
    let de = p.east_m - center.east_m;
    dn * dn + de * de <= radius_m * radius_m
}

/// Точка в полігоні (ray casting). Менше 3 вершин — false.
pub fn in_polygon(p: PointM, poly: &[PointM]) -> bool {
    if poly.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = poly.len() - 1; // попередня вершина
    for (i, a) in poly.iter().enumerate() {
        let b = poly[j];
        // Сторона a-b перетинає горизонталь точки?
        if (a.north_m > p.north_m) != (b.north_m > p.north_m) {
            let east_at_cross = a.east_m
                + (p.north_m - a.north_m) * (b.east_m - a.east_m) / (b.north_m - a.north_m);
            if p.east_m < east_at_cross {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::*;

    const KYIV: LatLon = LatLon {
        lat_deg: 50.4501,
        lon_deg: 30.5234,
    };

    #[test]
    fn offset_and_back() {
        let p = offset_m(KYIV, 50.0, 30.0);
        let local = to_local_m(KYIV, p);
        assert!((local.north_m - 50.0).abs() < 0.01 && (local.east_m - 30.0).abs() < 0.01);
        assert!((distance_m(KYIV, p) - 58.31).abs() < 0.05);
    }

    #[test]
    fn zones() {
        let square = [
            PointM::new(30.0, 10.0),
            PointM::new(30.0, 40.0),
            PointM::new(50.0, 40.0),
            PointM::new(50.0, 10.0),
        ];
        assert!(in_polygon(PointM::new(40.0, 25.0), &square));
        assert!(!in_polygon(PointM::new(0.0, 0.0), &square));
        assert!(!in_polygon(PointM::new(40.0, 25.0), &square[..2]));
        assert!(in_circle(PointM::new(80.0, 0.0), PointM::default(), 80.0));
        assert_eq!(deg_to_e7(50.45010004), 504_501_000);
    }
}

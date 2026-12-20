//! Геометрія на площині (вправа 6).

/// Відстань між точками (x1, y1) і (x2, y2) у тих самих одиницях, що й координати.
///
/// ```
/// use drone::geo::distance2d;
/// assert_eq!(distance2d(0.0, 0.0, 3.0, 4.0), 5.0);
/// ```
pub fn distance2d(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    (x2 - x1).hypot(y2 - y1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_point_is_zero() {
        assert_eq!(distance2d(5.0, -2.0, 5.0, -2.0), 0.0);
    }

    #[test]
    fn symmetric() {
        assert_eq!(
            distance2d(1.0, 2.0, 4.0, 6.0),
            distance2d(4.0, 6.0, 1.0, 2.0)
        );
    }
}

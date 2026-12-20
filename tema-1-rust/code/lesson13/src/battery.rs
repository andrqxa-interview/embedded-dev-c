//! Батарея LiPo: відсоток заряду за напругою (готовий код, приклад модуля з тестами).

const EMPTY_V: f64 = 3.5; // В на банку = 0%
const FULL_V: f64 = 4.2; // В на банку = 100%

/// Відсоток заряду LiPo-батареї за напругою пакета.
///
/// 3.5 В на банку = 0%, 4.2 В на банку = 100%, між ними - лінійно, результат 0..=100.
///
/// ```
/// use drone::battery::percent;
/// assert_eq!(percent(15.4, 4), 50);
/// assert_eq!(percent(12.0, 0), 0);
/// ```
pub fn percent(pack_voltage: f64, cells: u8) -> u8 {
    if cells == 0 {
        return 0;
    }
    let per_cell = pack_voltage / f64::from(cells);
    let p = (per_cell - EMPTY_V) / (FULL_V - EMPTY_V) * 100.0;
    p.clamp(0.0, 100.0).round() as u8
}

/// Текстовий статус: "OK" (>= 50%), "LOW" (20..=49%), "CRITICAL" (< 20%).
pub fn status(percent: u8) -> &'static str {
    match percent {
        50.. => "OK",
        20..=49 => "LOW",
        _ => "CRITICAL",
    }
}

// Модульні тести: компілюються лише для `cargo test`
#[cfg(test)]
mod tests {
    use super::*; // усе з батьківського модуля, включно з приватним

    #[test]
    fn full_and_empty() {
        assert_eq!(percent(16.8, 4), 100);
        assert_eq!(percent(14.0, 4), 0);
    }

    #[test]
    fn clamped() {
        assert_eq!(percent(20.0, 4), 100);
        assert_eq!(percent(10.0, 4), 0);
    }

    #[test]
    fn status_edges() {
        assert_eq!(status(50), "OK");
        assert_eq!(status(49), "LOW");
        assert_eq!(status(19), "CRITICAL");
    }
}

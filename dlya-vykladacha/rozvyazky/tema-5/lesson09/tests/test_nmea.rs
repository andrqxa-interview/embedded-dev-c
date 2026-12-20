//! Урок 9. Тести розбору NMEA GGA. Вправа 2: заміни todo!() справжніми перевірками.
//! Контрольні суми в реченнях нижче правильні (крім спеціально зіпсованих).
//! РОЗВ'ЯЗОК для викладача
use lesson09::nmea::{MAX_LEN, checksum, checksum_ok, parse_gga};

const KYIV: &str = "$GPGGA,101530.00,5027.0060,N,03031.4040,E,1,12,0.8,179.5,M,27.3,M,,*6A";
const NO_FIX: &str = "$GPGGA,101530.00,,,,,0,00,99.99,,,,,,*60";
const SOUTH_WEST: &str = "$GPGGA,101530.00,3352.1200,S,15112.6000,W,1,07,1.1,58.0,M,20.0,M,,*59";
const RMC: &str = "$GPRMC,101530.00,A,5027.0060,N,03031.4040,E,0.0,0.0,051226,,,A*5D";

// Дробові порівнюємо з допуском: assert_eq! на f64 впаде через 50.45009999.
fn assert_near(actual: f64, expected: f64, tol: f64) {
    assert!(
        (actual - expected).abs() <= tol,
        "expected {expected} ± {tol}, got {actual}"
    );
}

// Готовий: класичний приклад з документації NMEA, сума 0x47.
#[test]
fn checksum_of_reference_sentence() {
    assert_eq!(
        checksum("$GPGGA,123519,4807.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,*47"),
        Some(0x47)
    );
    assert!(checksum_ok(KYIV));
}

// Готовий: без '$' або без '*' - це не NMEA.
#[test]
fn checksum_format_errors() {
    assert_eq!(checksum("GPGGA,1*00"), None);
    assert_eq!(checksum("$GPGGA,1,2,3"), None);
}

// Вправа 2а (★★). Речення KYIV: Some; широта 50.4501, довгота 30.5234 (допуск 1e-5),
// фіксація 1, супутників 12, висота 179.5 (допуск 0.01). Використай assert_near.
#[test]
fn parse_kyiv() {
    let fix = parse_gga(KYIV).expect("KYIV must parse");
    assert_near(fix.lat_deg, 50.4501, 1e-5);
    assert_near(fix.lon_deg, 30.5234, 1e-5);
    assert_eq!(fix.fix_quality, 1);
    assert_eq!(fix.satellites, 12);
    assert_near(fix.altitude_m, 179.5, 0.01);
}

// Вправа 2б (★). Південна і західна півкулі - від'ємні: SOUTH_WEST -> -33.868667, -151.21.
#[test]
fn parse_south_west_is_negative() {
    let fix = parse_gga(SOUTH_WEST).expect("SOUTH_WEST must parse");
    assert_near(fix.lat_deg, -33.868667, 1e-5);
    assert_near(fix.lon_deg, -151.21, 1e-5);
}

// Вправа 2в (★). Немає фіксації (NO_FIX): розбір успішний, fix_quality = 0, супутників 0, координати 0.
#[test]
fn no_fix_is_not_an_error() {
    let fix = parse_gga(NO_FIX).expect("NO_FIX must parse");
    assert_eq!(fix.fix_quality, 0);
    assert_eq!(fix.satellites, 0);
    assert_eq!((fix.lat_deg, fix.lon_deg), (0.0, 0.0));
}

// Вправа 2г (★★). Зіпсовані дані -> None:
//   - KYIV з неправильною сумою (*6B замість *6A);
//   - речення RMC (це не GGA);
//   - без контрольної суми ("...M,,");
//   - фіксація 1, а координат немає (сума *56): "$GPGGA,101530.00,,,,,1,12,0.8,179.5,M,27.3,M,,*56".
#[test]
fn broken_sentences_are_rejected() {
    let broken = [
        KYIV.replace("*6A", "*6B"),
        RMC.to_string(),
        KYIV.replace("*6A", ""),
        "$GPGGA,101530.00,,,,,1,12,0.8,179.5,M,27.3,M,,*56".to_string(),
    ];
    for s in &broken {
        assert_eq!(parse_gga(s), None, "{s}");
    }
}

// Вправа 2д (★★★). Задовге речення (понад MAX_LEN = 82 символи) -> None, навіть якщо сума
// правильна. Склади його сам: KYIV, але з довгим полем часу; суму порахуй через checksum і
// допиши format!("{body}{sum:02X}").
#[test]
fn too_long_sentence_is_rejected() {
    let body =
        "$GPGGA,101530.00000000000000000000,5027.0060,N,03031.4040,E,1,12,0.8,179.5,M,27.3,M,,*";
    let sum = checksum(body).expect("body has $ and *");
    let sentence = format!("{body}{sum:02X}");
    assert!(sentence.len() > MAX_LEN);
    assert!(checksum_ok(&sentence));
    assert_eq!(parse_gga(&sentence), None);
}

// Вправа 4 (★★): покриття показало, що малі літери в сумі не перевірені - ось тест на них.
#[test]
fn lowercase_checksum_is_accepted() {
    assert!(checksum_ok(&KYIV.replace("*6A", "*6a")));
}

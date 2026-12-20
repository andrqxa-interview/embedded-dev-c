//! Тести монітора батареї (урок 9). Упав тест - cargo test повертає 101, і CI покаже червоне.
use battery_monitor::{battery_percent, format_voltage, is_low_battery};

#[test]
fn percent_in_range() {
    assert_eq!(battery_percent(12600, 3), 100);
    assert_eq!(battery_percent(12450, 3), 94);
}

#[test]
fn percent_is_clamped() {
    assert_eq!(battery_percent(9000, 3), 0);
    assert_eq!(battery_percent(12900, 3), 100);
}

#[test]
fn zero_cells_gives_zero() {
    assert_eq!(battery_percent(12000, 0), 0);
}

#[test]
fn voltage_has_two_decimals() {
    assert_eq!(format_voltage(12050), "12.05 V");
}

#[test]
fn low_battery_warning() {
    assert!(is_low_battery(battery_percent(10200, 3)));
    assert!(!is_low_battery(battery_percent(10500, 3)));
}

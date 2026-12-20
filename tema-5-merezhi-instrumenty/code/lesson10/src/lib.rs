//! Монітор батареї LiPo (виправлена версія з уроку 8).

/// Заряд 0..100 %: 3300 мВ на банку = 0 %, 4200 мВ = 100 %, лінійно. cells == 0 -> 0.
pub fn battery_percent(millivolts: u16, cells: u8) -> u8 {
    if cells == 0 {
        return 0;
    }
    let per_cell_mv = millivolts / u16::from(cells);
    ((per_cell_mv.clamp(3300, 4200) - 3300) / 9) as u8
}

/// "12.45 V" - завжди дві цифри після крапки.
pub fn format_voltage(millivolts: u16) -> String {
    format!("{}.{:02} V", millivolts / 1000, millivolts % 1000 / 10)
}

/// Чи пора попереджати оператора (менше 20 %).
pub fn is_low_battery(percent: u8) -> bool {
    percent < 20
}

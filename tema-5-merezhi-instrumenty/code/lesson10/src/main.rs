//! Використання: battery-monitor <мілівольти> [банок, за замовчуванням 3]
use std::process::ExitCode;

use battery_monitor::{battery_percent, format_voltage, is_low_battery};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let (Some(mv), Some(cells)) = (
        args.get(1).and_then(|a| a.parse::<u16>().ok()),
        args.get(2).map_or(Some(3), |a| a.parse::<u8>().ok()),
    ) else {
        eprintln!("Використання: battery-monitor <мілівольти 0..65535> [банок]");
        return ExitCode::from(2);
    };
    let percent = battery_percent(mv, cells);
    let low = if is_low_battery(percent) { " LOW" } else { "" };
    println!("{}, {cells}S: {percent}%{low}", format_voltage(mv));
    ExitCode::SUCCESS
}

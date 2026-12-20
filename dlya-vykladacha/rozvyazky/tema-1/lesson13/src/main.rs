// main.rs - програма: монітор батареї і кадр телеметрії.
// Запуск: cargo run

use drone::telemetry::{TelemetryFrame, checksum, format_frame};
use drone::{battery, geo};

fn main() {
    const CELLS: u8 = 4; // батарея 4S
    let voltages = [16.8, 15.4, 14.6, 14.0, 13.2];

    println!("Монітор батареї 4S");
    for v in voltages {
        let p = battery::percent(v, CELLS);
        println!("  {v:.1} В -> {p}% [{}]", battery::status(p));
    }

    let frame = TelemetryFrame {
        altitude: 120.5,
        battery: battery::percent(15.4, CELLS),
        gps_fix: true,
    };
    let line = format_frame(&frame);
    println!("Кадр телеметрії: {line:?}");
    println!("Контрольна сума: {}", checksum(&line));

    let d = geo::distance2d(0.0, 0.0, 30.0, 40.0);
    println!("Відстань до точки: {d:.1} м");
}

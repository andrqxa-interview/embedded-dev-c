// Контрольна сума рядка з аргументу (вправа 7).
// Запуск: cargo run --bin checksum -- "ALT=1.0;BAT=5;GPS=0"

use drone::telemetry::checksum;

fn main() {
    let Some(text) = std::env::args().nth(1) else {
        eprintln!("використання: checksum <рядок>");
        std::process::exit(2);
    };
    println!("{}", checksum(&text));
}

// Урок 2. Програма, яка читає аргументи командного рядка.
// Збірка:  rustc --edition 2024 example.rs
// Запуск:  ./example telemetry.csv --verbose

fn main() {
    // args - слова команди: args[0] - ім'я програми, args[1] - перший аргумент і т.д.
    let args: Vec<String> = std::env::args().collect();

    println!("Програма запущена як: {}", args[0]);
    println!("Кількість аргументів: {}", args.len() - 1);

    for i in 1..args.len() {
        println!("  аргумент {i}: {}", args[i]);
    }

    if args.len() < 2 {
        println!("Підказка: спробуй ./example telemetry.csv --verbose");
        std::process::exit(1); // код повернення 1 = "щось не так"
    }

    let file_name = &args[1];
    println!("Буду читати файл телеметрії: {file_name}");

    // Рядки в Rust порівнюються звичайним == (детально - в уроці 8)
    if args.len() >= 3 && args[2] == "--verbose" {
        println!("Режим докладного виводу увімкнено");
    }
}

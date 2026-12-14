// Урок 1. Вправи: рахуємо ресурси комп'ютера і мікроконтролера.
// Твоє завдання — замінити "0" у кожній функції на правильну формулу.
// Нічого іншого поки змінювати не треба. Знак множення — *, ділення — /.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises
#![allow(unused)] // поки вправи не зроблені, параметри не використовуються

// Вправа 1 (★): перевести кілобайти в байти. 1 КБ = 1024 байти.
fn kb_to_bytes(kb: u64) -> u64 {
    // TODO: поверни kb, помножене на 1024
    0
}

// Вправа 2 (★): перевести гігагерци в мегагерци. 1 ГГц = 1000 МГц.
fn ghz_to_mhz(ghz: u64) -> u64 {
    // TODO
    0
}

// Вправа 3 (★★): скільки записів по record_bytes байтів влізе в ram_bytes байтів.
// Ділення цілих чисел у Rust відкидає остачу: 10 / 3 = 3 — це саме те, що треба.
// Якщо record_bytes дорівнює 0 — поверни 0 (ділення на нуль аварійно зупинить програму!).
fn records_that_fit(ram_bytes: u64, record_bytes: u64) -> u64 {
    // TODO: спершу перевір record_bytes == 0, потім поділи
    0
}

// Вправа 4 (★★): скільки мікросекунд займуть cycles тактів на частоті freq_mhz.
// На частоті 180 МГц процесор робить 180 тактів за 1 мікросекунду.
// Отже: мікросекунди = такти / частота_в_МГц.
fn cycles_to_microseconds(cycles: u64, freq_mhz: u64) -> u64 {
    // TODO
    0
}

// Вправа 5 (★★★): скільки секунд можна писати лог у флеш розміром flash_kb,
// якщо щосекунди пишемо bytes_per_second байтів. Не забудь перевести КБ у байти
// (можеш викликати свою функцію kb_to_bytes). Якщо bytes_per_second == 0 — поверни 0.
fn logging_seconds(flash_kb: u64, bytes_per_second: u64) -> u64 {
    // TODO
    0
}

fn main() {
    let mut failed = 0;
    let mut check = |ok: bool, name: &str| {
        if ok {
            println!("[OK]   {name}");
        } else {
            println!("[FAIL] {name}");
            failed += 1;
        }
    };

    check(kb_to_bytes(1) == 1024, "kb_to_bytes(1) == 1024");
    check(kb_to_bytes(128) == 131072, "kb_to_bytes(128) == 131072 (RAM STM32F446)");
    check(kb_to_bytes(0) == 0, "kb_to_bytes(0) == 0");

    check(ghz_to_mhz(3) == 3000, "ghz_to_mhz(3) == 3000");

    check(records_that_fit(1024, 32) == 32, "records_that_fit(1024, 32) == 32");
    check(records_that_fit(100, 32) == 3, "records_that_fit(100, 32) == 3 (остача відкидається)");
    check(records_that_fit(100, 0) == 0, "records_that_fit(100, 0) == 0 (захист від ділення на 0)");

    check(cycles_to_microseconds(180, 180) == 1, "cycles_to_microseconds(180, 180) == 1");
    check(cycles_to_microseconds(18000, 180) == 100, "cycles_to_microseconds(18000, 180) == 100");

    check(logging_seconds(512, 64) == 8192, "logging_seconds(512, 64) == 8192");
    check(logging_seconds(512, 0) == 0, "logging_seconds(512, 0) == 0");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

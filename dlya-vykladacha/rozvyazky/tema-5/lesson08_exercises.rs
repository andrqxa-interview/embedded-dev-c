// Урок 8. Вправи: виправ помилки з buggy.rs. Тести нижче - це регресійні тести до твого баг-репорту.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises
// Розв'язок для викладача.

// Вправа 1 (★★). Заряд у відсотках для LiPo з cells банок.
// Специфікація: напруга на банку = millivolts / cells (у мілівольтах, ціле ділення);
// 3300 мВ і нижче = 0%, 4200 мВ і вище = 100%, між ними - лінійно, дробову частину відкинути:
//   percent = (per_cell_mv - 3300) * 100 / 900.
// cells == 0 - повернути 0 (ціле ділення на нуль у Rust - паніка, навіть у release).
// Було: millivolts / 1000 - ціле ділення губило дробову частину вольтів; немає меж 0..100; cells == 0.
fn battery_percent(millivolts: u16, cells: u8) -> i32 {
    if cells == 0 {
        return 0;
    }
    let per_cell_mv = i32::from(millivolts / u16::from(cells));
    ((per_cell_mv - 3300) * 100 / 900).clamp(0, 100)
}

// Вправа 2 (★). Напруга для екрана: завжди дві цифри після крапки: 12450 -> "12.45 V", 12050 -> "12.05 V".
// Було: {} без ширини - 5 сотих друкувались як "5", а не "05".
fn format_voltage(millivolts: u16) -> String {
    format!("{}.{:02} V", millivolts / 1000, millivolts % 1000 / 10)
}

fn is_low_battery(percent: i32) -> bool {
    percent < 20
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

    // Регресійні тести до баг-репорту: значення з телеметрії, на яких помилка проявлялась.
    check(
        battery_percent(12600, 3) == 100,
        "1: 12.60 В, 3S (4.20 В/банку) -> 100%",
    );
    check(
        battery_percent(12450, 3) == 94,
        "1: 12.45 В, 3S -> 94% (було 77%)",
    );
    check(battery_percent(12050, 3) == 79, "1: 12.05 В, 3S -> 79%");
    check(battery_percent(11100, 3) == 44, "1: 11.10 В, 3S -> 44%");
    check(
        battery_percent(9900, 3) == 0,
        "1: 9.90 В (3.30 В/банку) -> 0%",
    );
    check(
        battery_percent(9000, 3) == 0,
        "1: нижче 3.30 В/банку -> 0%, не від'ємне",
    );
    check(
        battery_percent(12900, 3) == 100,
        "1: вище 4.20 В/банку (щойно з зарядки) -> 100%, не більше",
    );
    check(
        battery_percent(16800, 4) == 100 && battery_percent(22200, 6) == 44,
        "1: 4S і 6S",
    );
    check(
        battery_percent(12000, 0) == 0,
        "1: cells = 0 -> 0 (без ділення на нуль)",
    );

    check(format_voltage(12450) == "12.45 V", "2: 12450 -> 12.45 V");
    check(
        format_voltage(12050) == "12.05 V",
        "2: 12050 -> 12.05 V (було 12.5 V)",
    );
    check(format_voltage(9600) == "9.60 V", "2: 9600 -> 9.60 V");
    check(format_voltage(0) == "0.00 V", "2: 0 -> 0.00 V");

    check(
        !is_low_battery(battery_percent(10500, 3)),
        "3: 10.50 В, 3S (22%) - ще не LOW",
    );
    check(
        is_low_battery(battery_percent(10200, 3)),
        "3: 10.20 В, 3S (11%) - LOW",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

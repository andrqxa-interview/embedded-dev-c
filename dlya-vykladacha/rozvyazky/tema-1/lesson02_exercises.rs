// Урок 2. Розв'язки вправ: тест на знання команд терміналу.
// Впиши в лапки правильну команду або шлях. Спершу спробуй кожну команду в терміналі!
// Збірка: rustc --edition 2024 exercises.rs && ./exercises

// Вправа 1 (★): команда, яка показує, в якій папці ти зараз знаходишся.
const CMD_WHERE_AM_I: &str = "pwd";

// Вправа 2 (★): команда (з ключем), яка показує ВСІ файли, включно з прихованими (що
// починаються з крапки), у детальному форматі (права, розмір, дата).
const CMD_LIST_ALL_DETAILED: &str = "ls -la";

// Вправа 3 (★): шлях до диска C: Windows зсередини WSL.
const WSL_PATH_TO_DISK_C: &str = "/mnt/c";

// Вправа 4 (★★): команда, яка одним махом створює вкладені папки logs/2026/flight1
// (навіть якщо logs ще не існує).
const CMD_MAKE_NESTED: &str = "mkdir -p logs/2026/flight1";

// Вправа 5 (★★): команда, яка знаходить у файлі flight.log усі рядки зі словом ERROR.
const CMD_FIND_ERRORS: &str = "grep ERROR flight.log";

// Вправа 6 (★★): команда, яка встановлює лінкер, бібліотеку C та інші базові інструменти
// в Ubuntu/WSL (одним пакетом, з ключем -y). Починається з sudo.
const CMD_INSTALL_BUILD_TOOLS: &str = "sudo apt install -y build-essential";

// Вправа 7 (★★★): одна команда, яка перейде в батьківську папку (на рівень вище).
const CMD_GO_UP: &str = "cd ..";

// Вправа 8 (★★★): для команди  ./drone_log flight.csv --gps  чому дорівнюють args.len()
// і args[2]? Впиши число і рядок.
const ARGS_LEN: usize = 3;
const ARGS2_VALUE: &str = "--gps";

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

    // [a, b].contains(&x) - чи є x серед дозволених варіантів
    check(CMD_WHERE_AM_I == "pwd", "команда 'де я?'");
    check(["ls -la", "ls -al", "ls -l -a"].contains(&CMD_LIST_ALL_DETAILED), "детальний список з прихованими");
    check(["/mnt/c", "/mnt/c/", "/mnt/c/."].contains(&WSL_PATH_TO_DISK_C), "шлях до диска C: у WSL");
    check(CMD_MAKE_NESTED == "mkdir -p logs/2026/flight1", "створення вкладених папок");
    check(
        ["grep ERROR flight.log", "grep \"ERROR\" flight.log", "grep 'ERROR' flight.log"].contains(&CMD_FIND_ERRORS),
        "пошук рядків з ERROR",
    );
    check(
        [
            "sudo apt install -y build-essential",
            "sudo apt install build-essential -y",
            "sudo apt-get install -y build-essential",
        ]
        .contains(&CMD_INSTALL_BUILD_TOOLS),
        "встановлення build-essential",
    );
    check(["cd ..", "cd ../", "cd ./.."].contains(&CMD_GO_UP), "перехід на рівень вище");
    check(ARGS_LEN == 3 && ARGS2_VALUE == "--gps", "args.len() і args[2]");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

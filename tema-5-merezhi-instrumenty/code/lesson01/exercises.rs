// Урок 1. Вправи: права доступу, сигнали, "grep/uniq" і PATH своїми руками.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises
#![allow(unused)]

use std::collections::HashMap;

// Вправа 1 (★). Права як у `ls -l` (9 символів) -> вісімкове число, як для chmod.
// "rwxr-x---" -> 0o750 (у Rust вісімкове число пишуть з префіксом 0o: 0o750 == 488).
// Кожна трійка: r = 4, w = 2, x = 1, '-' = 0. Якщо рядок не з 9 символів - None.
fn perms_to_octal(perms: &str) -> Option<u32> {
    // TODO
    Some(0)
}

// Вправа 2 (★★). Навпаки: 0o644 -> "rw-r--r--". Підказка: (mode >> 6) & 7 - права власника.
fn octal_to_perms(mode: u32) -> String {
    // TODO
    String::new()
}

// Вправа 3 (★). Номер сигналу за назвою (як у `kill -l`):
// SIGHUP 1, SIGINT 2, SIGKILL 9, SIGTERM 15. Інша назва - None.
fn signal_number(name: &str) -> Option<i32> {
    // TODO
    Some(0)
}

// Вправа 4 (★). Аналог `grep -c word`: скільки рядків МІСТЯТЬ слово word.
// Підказка: line.contains(word).
fn count_matches(lines: &[&str], word: &str) -> usize {
    // TODO
    0
}

// Вправа 5 (★★). Аналог `awk '{print $N}' | sort | uniq -c`:
// для кожного рядка взяти поле номер field (з 1, розділювач - пробіли) і порахувати,
// скільки разів зустрілось кожне значення. Рядки, де полів менше, пропустити.
// Підказка: line.split_whitespace().nth(..), *map.entry(value).or_insert(0) += 1.
// Ключі - &str, що вказують всередину рядків lines: нічого не копіюється.
fn count_field<'a>(lines: &[&'a str], field: usize) -> HashMap<&'a str, usize> {
    // TODO
    HashMap::new()
}

// Вправа 6 (★★★). Як оболонка шукає програму (`which`).
// path_var - рядок як $PATH: "/usr/local/bin:/usr/bin:/bin".
// existing - повні шляхи файлів, що існують: ["/usr/bin/gcc", ...].
// Повернути ПЕРШИЙ шлях каталог + "/" + program, що є в existing. Немає - None.
// Порожні елементи PATH (дві двокрапки підряд) пропускати. Підказка: path_var.split(':'), format!.
fn find_in_path(path_var: &str, existing: &[&str], program: &str) -> Option<String> {
    // TODO
    Some(String::new())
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

    check(
        perms_to_octal("rwxr-x---") == Some(0o750),
        "1: rwxr-x--- == 0o750",
    );
    check(
        perms_to_octal("rw-r--r--") == Some(0o644),
        "1: rw-r--r-- == 0o644",
    );
    check(perms_to_octal("---------") == Some(0), "1: --------- == 0");
    check(
        perms_to_octal("rwx").is_none(),
        "1: закороткий рядок -> None",
    );

    check(
        octal_to_perms(0o755) == "rwxr-xr-x",
        "2: 0o755 -> rwxr-xr-x",
    );
    check(
        octal_to_perms(0o600) == "rw-------",
        "2: 0o600 -> rw------- (приватний ключ ssh)",
    );
    check(octal_to_perms(0) == "---------", "2: 0 -> ---------");

    check(signal_number("SIGTERM") == Some(15), "3: SIGTERM == 15");
    check(signal_number("SIGKILL") == Some(9), "3: SIGKILL == 9");
    check(
        signal_number("SIGINT") == Some(2) && signal_number("SIGHUP") == Some(1),
        "3: SIGINT == 2, SIGHUP == 1",
    );
    check(
        signal_number("SIGFLY").is_none(),
        "3: невідомий сигнал -> None",
    );

    let log = [
        "10:00:21 WARN  GPS   low sats=5",
        "10:00:23 ERROR GPS   fix lost",
        "10:00:33 ERROR LINK  heartbeat timeout",
        "10:00:40 WARN  BATT  low voltage",
        "10:00:44 ERROR LINK  heartbeat timeout",
        "short",
    ];
    check(
        count_matches(&log, "ERROR") == 3,
        "4: ERROR зустрічається в 3 рядках",
    );
    check(count_matches(&log, "timeout") == 2, "4: timeout у 2 рядках");
    check(count_matches(&[], "ERROR") == 0, "4: порожній лог -> 0");

    let c = count_field(&log, 3);
    check(
        c.len() == 3
            && c.get("GPS") == Some(&2)
            && c.get("LINK") == Some(&2)
            && c.get("BATT") == Some(&1),
        "5: поле 3 - GPS 2, LINK 2, BATT 1 (рядок 'short' пропущено)",
    );
    let c = count_field(&log, 2);
    check(
        c.get("ERROR") == Some(&3) && c.get("WARN") == Some(&2),
        "5: поле 2 - ERROR 3, WARN 2",
    );
    let c = count_field(&log, 1);
    check(
        c.get("short") == Some(&1),
        "5: поле 1 є навіть у короткому рядку",
    );

    let files = [
        "/usr/bin/gcc",
        "/usr/local/bin/cmake",
        "/usr/bin/cmake",
        "/bin/ls",
    ];
    let path = "/home/oleh/bin:/usr/local/bin:/usr/bin::/bin";
    check(
        find_in_path(path, &files, "gcc").as_deref() == Some("/usr/bin/gcc"),
        "6: gcc знайдено в /usr/bin",
    );
    check(
        find_in_path(path, &files, "cmake").as_deref() == Some("/usr/local/bin/cmake"),
        "6: перемагає ПЕРШИЙ каталог у PATH",
    );
    check(
        find_in_path(path, &files, "ls").as_deref() == Some("/bin/ls"),
        "6: порожній елемент PATH не заважає",
    );
    check(
        find_in_path(path, &files, "tcpdump").is_none(),
        "6: немає -> None",
    );
    check(
        find_in_path("", &files, "ls").is_none(),
        "6: порожній PATH -> None",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

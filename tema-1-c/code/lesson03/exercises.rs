// Урок 3. Вправи: перші функції і читання помилок компілятора.
// Заміни заглушки (0, "", ' ' в кінці функцій) на правильні значення.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises
#![allow(unused)]

// Вправа 1 (★): поверни рядок "Система готова" (точно так, без крапки).
fn ready_message() -> &'static str {
    // TODO
    ""
}

// Вправа 2 (★): перевести хвилини в секунди.
fn minutes_to_seconds(minutes: i32) -> i32 {
    // TODO
    0
}

// Вправа 3 (★): скільки відсотків заряду залишилось, якщо витрачено used відсотків.
fn battery_left(used: i32) -> i32 {
    // TODO
    0
}

// Компілятор видав таке повідомлення:
//
// error: expected `;`, found `println`
//  --> e1.rs:3:29
//   |
// 3 |     println!("Дрон готовий")
//   |                             ^ help: add `;` here
// 4 |     println!("Заряд: {battery}");
//   |     ------- unexpected token

// Вправа 4 (★★): у якому рядку помилка? Поверни номер рядка.
fn error_line() -> i32 {
    // TODO
    0
}

// Вправа 5 (★★): у якій позиції (колонці) рядка помилка? Поверни номер колонки.
fn error_column() -> i32 {
    // TODO
    0
}

// Вправа 6 (★★): який символ забули поставити? Поверни його в одинарних лапках,
// наприклад 'x'
fn missing_symbol() -> char {
    // TODO
    ' '
}

// Вправа 7 (★★★): який заповнювач треба написати в println!, щоб надрукувати
// дробове число з ОДНИМ знаком після коми (15.4 замість 15.400000001)?
// Поверни його як рядок, наприклад "{:x}"
fn placeholder_for_one_decimal() -> &'static str {
    // TODO
    ""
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

    check(ready_message() == "Система готова", "ready_message() == \"Система готова\"");
    check(minutes_to_seconds(25) == 1500, "minutes_to_seconds(25) == 1500");
    check(minutes_to_seconds(0) == 0, "minutes_to_seconds(0) == 0");
    check(battery_left(72) == 28, "battery_left(72) == 28");
    check(battery_left(0) == 100, "battery_left(0) == 100");
    check(error_line() == 3, "рядок помилки");
    check(error_column() == 29, "колонка помилки");
    check(missing_symbol() == ';', "пропущений символ");
    check(placeholder_for_one_decimal() == "{:.1}", "заповнювач для 1 знака після коми");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

// Тема 3, урок 4. Розв'язки вправ: кнопка з активним LOW, блимання без затримок, дребезг.
// Збірка: rustc --edition 2024 lesson04_exercises.rs && ./lesson04_exercises

/// Рівень піна, як embassy_stm32::gpio::Level.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Level {
    Low,
    High,
}

// Вправа 1 (★): кнопка підключена до GND з підтяжкою (Pull::Up), тож натиснута = Level::Low.
// Поверни true, якщо кнопка натиснута.
fn is_pressed_active_low(level: Level) -> bool {
    level == Level::Low
}

// Вправа 2 (★★): світлодіод блимає з періодом period_ms: перша половина періоду - горить (High),
// друга - ні. Який рівень має бути в момент t_ms (від початку)? period_ms == 0 -> Low.
// Так можна блимати без затримок: led.set_level(blink_level(Instant::now().as_millis(), 1000)).
// Підказка: залишок від ділення t_ms на period_ms.
fn blink_level(t_ms: u64, period_ms: u64) -> Level {
    if period_ms == 0 {
        return Level::Low;
    }
    if t_ms % period_ms < period_ms / 2 {
        Level::High
    } else {
        Level::Low
    }
}

// Вправа 3 (★★): порахувати натискання БЕЗ фільтра: кількість переходів High -> Low
// у послідовності рівнів. Так рахує наївний код - і помиляється через дребезг.
// Підказка: levels.windows(2) дає пари сусідніх елементів.
fn count_raw_presses(levels: &[Level]) -> usize {
    levels
        .windows(2)
        .filter(|w| w[0] == Level::High && w[1] == Level::Low)
        .count()
}

#[derive(Clone, Copy)]
struct Sample {
    time_ms: u64,
    level: Level,
}

// Вправа 4 (★★★): порахувати натискання З усуненням дребезгу (логіка Debouncer з lesson04_gpio.rs).
//   stable = High, last_raw = High, last_change = 0 (до першого відліку кнопка відпущена).
//   Для кожного відліку s:
//     якщо s.level != last_raw -> last_raw = s.level, last_change = s.time_ms;
//     якщо s.time_ms - last_change >= debounce_ms і s.level != stable -> stable = s.level;
//          якщо новий stable == Low - це одне натискання.
fn count_debounced_presses(samples: &[Sample], debounce_ms: u64) -> usize {
    let mut stable = Level::High;
    let mut last_raw = Level::High;
    let mut last_change = 0;
    let mut presses = 0;
    for s in samples {
        if s.level != last_raw {
            last_raw = s.level;
            last_change = s.time_ms;
        }
        if s.time_ms - last_change >= debounce_ms && s.level != stable {
            stable = s.level;
            if stable == Level::Low {
                presses += 1;
            }
        }
    }
    presses
}

/// Помічник для тестів: рядок "1100..." -> рівні.
fn levels(s: &str) -> Vec<Level> {
    s.chars()
        .map(|c| if c == '1' { Level::High } else { Level::Low })
        .collect()
}

/// Помічник для тестів: рядок "1100..." -> відліки раз на 1 мс.
fn samples(s: &str) -> Vec<Sample> {
    levels(s)
        .into_iter()
        .enumerate()
        .map(|(i, level)| Sample {
            time_ms: i as u64,
            level,
        })
        .collect()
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

    check(is_pressed_active_low(Level::Low), "1: LOW = натиснута");
    check(!is_pressed_active_low(Level::High), "1: HIGH = відпущена");

    check(blink_level(0, 1000) == Level::High, "2: t=0 -> High");
    check(blink_level(499, 1000) == Level::High, "2: t=499 -> High");
    check(blink_level(500, 1000) == Level::Low, "2: t=500 -> Low");
    check(blink_level(1250, 1000) == Level::High, "2: t=1250 -> знову High");
    check(blink_level(123, 0) == Level::Low, "2: період 0 -> Low");

    // Одне натискання, але контакт "скаче" на початку і в кінці
    let bouncy = concat!(
        "1111",
        "0101100000000000000000000000000000000000",
        "1010011111111111111111111111111111111"
    );
    check(count_raw_presses(&levels("11001101")) == 2, "3: два чисті натискання");
    check(count_raw_presses(&[]) == 0, "3: порожньо -> 0");
    check(
        count_raw_presses(&levels("000")) == 0,
        "3: затиснута з самого початку - переходу немає",
    );
    check(
        count_raw_presses(&levels(bouncy)) == 5,
        "3: дребезг дає 5 \"натискань\" замість 1",
    );

    check(
        count_debounced_presses(&samples(bouncy), 20) == 1,
        "4: з фільтром 20 мс - рівно 1 натискання",
    );
    check(count_debounced_presses(&[], 20) == 0, "4: порожньо -> 0");
    check(
        count_debounced_presses(&samples("1111000000000011111111111111"), 20) == 0,
        "4: імпульс 10 мс коротший за фільтр - це завада",
    );
    let two = format!(
        "{}{}{}{}{}",
        "1".repeat(5),
        "0".repeat(30),
        "1".repeat(30),
        "0".repeat(30),
        "1".repeat(30)
    );
    check(
        count_debounced_presses(&samples(&two), 20) == 2,
        "4: два справжні натискання",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

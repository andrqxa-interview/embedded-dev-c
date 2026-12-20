// Урок 11. Розв'язки вправ: Result, ?, власні помилки, пошук багів.
// Збірка: rustc --edition 2024 -g exercises.rs && ./exercises

use std::fmt;
use std::num::IntErrorKind;

#[derive(Debug, PartialEq)]
enum ParseError {
    Empty,          // порожній рядок
    NotNumber,      // не ціле число: "8x", "-", " 5"
    OutOfRange,     // число, але не 0..=100 (у т.ч. від'ємне або дуже велике)
}

// Вправа 1 (★★): розібрати відсоток заряду. "" -> Empty; не число -> NotNumber;
// число поза 0..=100 -> OutOfRange. Підказка: розбирай у i64, щоб "-5" і "300" були числами.
// А "99999999999999999999" не влазить навіть в i64: e.kind() у помилки parse дорівнює
// &IntErrorKind::PosOverflow - це теж OutOfRange.
fn parse_percent(text: &str) -> Result<u8, ParseError> {
    if text.is_empty() {
        return Err(ParseError::Empty);
    }
    match text.parse::<i64>() {
        Ok(n) if (0..=100).contains(&n) => Ok(n as u8),
        Ok(_) => Err(ParseError::OutOfRange),
        Err(e) if matches!(e.kind(), IntErrorKind::PosOverflow | IntErrorKind::NegOverflow) => {
            Err(ParseError::OutOfRange)
        }
        Err(_) => Err(ParseError::NotNumber),
    }
}

// Вправа 2 (★): текст помилки для людини.
// Empty -> "порожній рядок", NotNumber -> "не число", OutOfRange -> "поза межами 0..=100".
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let text = match self {
            ParseError::Empty => "порожній рядок",
            ParseError::NotNumber => "не число",
            ParseError::OutOfRange => "поза межами 0..=100",
        };
        write!(f, "{text}")
    }
}

#[derive(Debug, PartialEq)]
enum PacketError {
    MissingField(&'static str), // немає поля "ALT" або "BAT"
    BadAltitude,                // ALT не розібралось як u16
    BadBattery(ParseError),     // BAT не розібралось - всередині причина
}

// Дозволяє ? автоматично перетворити ParseError у PacketError::BadBattery
impl From<ParseError> for PacketError {
    fn from(e: ParseError) -> Self {
        PacketError::BadBattery(e)
    }
}

// Вправа 3 (★★★): розібрати пакет "ALT=120;BAT=87" у (висота, заряд).
// Поля можуть іти в будь-якому порядку. Немає ALT -> MissingField("ALT"), немає BAT -> MissingField("BAT").
// ALT - u16 через parse (помилка -> BadAltitude, використай map_err).
// BAT - через твою parse_percent і оператор ? (From зробить решту).
// Підказка: for field in text.split(';') { if let Some(v) = field.strip_prefix("ALT=") { ... } }
fn parse_packet(text: &str) -> Result<(u16, u8), PacketError> {
    let mut alt = None;
    let mut bat = None;
    for field in text.split(';') {
        if let Some(v) = field.strip_prefix("ALT=") {
            alt = Some(v.parse::<u16>().map_err(|_| PacketError::BadAltitude)?);
        } else if let Some(v) = field.strip_prefix("BAT=") {
            bat = Some(parse_percent(v)?);
        }
    }
    let alt = alt.ok_or(PacketError::MissingField("ALT"))?;
    let bat = bat.ok_or(PacketError::MissingField("BAT"))?;
    Ok((alt, bat))
}

// Вправа 4 (★★): знайти номер точки маршруту за назвою; немає - Err з повідомленням
// "точку <name> не знайдено". Підказка: Option -> Result через .ok_or_else(|| format!(...)).
fn find_waypoint(names: &[&str], name: &str) -> Result<usize, String> {
    names
        .iter()
        .position(|&n| n == name)
        .ok_or_else(|| format!("точку {name} не знайдено"))
}

// Вправа 5 (★★): чи можна прочитати файл. Помилки ОС не панікують - їх повертає Result.
// Підказка: std::fs::File::open(path).is_ok()
fn file_readable(path: &str) -> bool {
    std::fs::File::open(path).is_ok()
}

// Вправа 6 (★★★): ЗНАЙДИ І ВИПРАВ БАГИ. Функція має рахувати середню напругу банок.
// Для порожнього зрізу - None. У коді ДВА баги. Перевірки нижче падають - чому?
// Скористайся dbg!(...) або rust-gdb: break exercises::average_volts, run, next, info locals.
fn average_volts(cells: &[f64]) -> Option<f64> {
    if cells.is_empty() {
        return None;
    }
    // Баги: цикл з 1 пропускав першу банку, .floor() відкидав дробову частину
    let sum: f64 = cells.iter().sum();
    Some(sum / cells.len() as f64)
}

// Вправа 7 (★★★): ЗНАЙДИ І ВИПРАВ БАГ. Скільки банок мають напругу НЕ ВИЩЕ порогу
// threshold (тобто <= threshold).
fn count_weak_cells(cells: &[f64], threshold: f64) -> usize {
    // Баг: було v < threshold, а треба "не вище" - <=
    cells.iter().filter(|&&v| v <= threshold).count()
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

    check(parse_percent("87") == Ok(87), "parse_percent(\"87\") == Ok(87)");
    check(parse_percent("0") == Ok(0) && parse_percent("100") == Ok(100), "parse_percent межі 0 і 100");
    check(parse_percent("") == Err(ParseError::Empty), "parse_percent(\"\") == Empty");
    check(parse_percent("8x") == Err(ParseError::NotNumber), "parse_percent(\"8x\") == NotNumber");
    check(parse_percent(" 5") == Err(ParseError::NotNumber), "parse_percent(\" 5\") == NotNumber");
    check(parse_percent("101") == Err(ParseError::OutOfRange), "parse_percent(\"101\") == OutOfRange");
    check(parse_percent("-5") == Err(ParseError::OutOfRange), "parse_percent(\"-5\") == OutOfRange");
    check(
        parse_percent("99999999999999999999") == Err(ParseError::OutOfRange),
        "parse_percent(20 дев'яток) == OutOfRange",
    );

    check(ParseError::Empty.to_string() == "порожній рядок", "Display: Empty");
    check(ParseError::NotNumber.to_string() == "не число", "Display: NotNumber");
    check(ParseError::OutOfRange.to_string() == "поза межами 0..=100", "Display: OutOfRange");

    check(parse_packet("ALT=120;BAT=87") == Ok((120, 87)), "parse_packet(ALT=120;BAT=87)");
    check(parse_packet("BAT=5;ALT=0") == Ok((0, 5)), "parse_packet(BAT=5;ALT=0) - інший порядок");
    check(parse_packet("BAT=87") == Err(PacketError::MissingField("ALT")), "немає ALT");
    check(parse_packet("ALT=1") == Err(PacketError::MissingField("BAT")), "немає BAT");
    check(parse_packet("ALT=high;BAT=87") == Err(PacketError::BadAltitude), "ALT=high -> BadAltitude");
    check(
        parse_packet("ALT=1;BAT=150") == Err(PacketError::BadBattery(ParseError::OutOfRange)),
        "BAT=150 -> BadBattery(OutOfRange)",
    );

    let route = ["HOME", "WP1", "WP2"];
    check(find_waypoint(&route, "WP2") == Ok(2), "find_waypoint(WP2) == Ok(2)");
    check(
        find_waypoint(&route, "WP9") == Err(String::from("точку WP9 не знайдено")),
        "find_waypoint(WP9) -> Err(\"точку WP9 не знайдено\")",
    );

    check(file_readable(file!()), "file_readable(file!()) (сам цей файл; запускай з папки розв'язку)");
    check(!file_readable("no_such_file.txt"), "!file_readable(\"no_such_file.txt\")");

    let cells = [4.1, 4.0, 3.9, 4.2];
    check(
        average_volts(&cells).is_some_and(|v| (v - 4.05).abs() < 1e-9),
        "average_volts([4.1, 4.0, 3.9, 4.2]) == 4.05",
    );
    check(average_volts(&[]).is_none(), "average_volts([]) == None");

    check(count_weak_cells(&cells, 4.0) == 2, "count_weak_cells(.., 4.0) == 2 (3.9 і рівно 4.0)");
    check(count_weak_cells(&cells, 3.5) == 0, "count_weak_cells(.., 3.5) == 0");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

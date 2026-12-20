// Урок 8. Розв'язки вправ: масиви, зрізи, рядки.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises

// Вправа 1 (★★): індекс максимального елемента. Для порожнього зрізу - None.
// Якщо максимумів кілька - індекс першого.
fn index_of_max(values: &[i32]) -> Option<usize> {
    if values.is_empty() {
        return None;
    }
    let mut best = 0;
    for (i, &v) in values.iter().enumerate().skip(1) {
        if v > values[best] {
            best = i;
        }
    }
    Some(best)
}

// Вправа 2 (★): скільки банок мають напругу НИЖЧЕ за поріг threshold.
fn count_below(cells: &[f64], threshold: f64) -> usize {
    cells.iter().filter(|&&c| c < threshold).count()
}

// Вправа 3 (★★): скопіювати в out тільки ті показання з input, що в межах [low, high].
// out - готовий буфер фіксованого розміру (як у прошивці: без виділення пам'яті).
// Поверни, скільки елементів записано. Якщо out закінчився - зупинись.
fn filter_range(input: &[i32], low: i32, high: i32, out: &mut [i32]) -> usize {
    let mut n = 0;
    for &v in input {
        if n == out.len() {
            break;
        }
        if (low..=high).contains(&v) {
            out[n] = v;
            n += 1;
        }
    }
    n
}

// Вправа 4 (★★): перевести байти тексту у ВЕЛИКІ латинські літери (b'a'..=b'z' -> b'A'..=b'Z')
// НА МІСЦІ. Інші байти не змінювати. Підказка: b'a' - b'A' == 32.
// Напиши циклом (готовий метод text.make_ascii_uppercase() - для перевірки себе).
fn to_upper_ascii(text: &mut [u8]) {
    for b in text.iter_mut() {
        if b.is_ascii_lowercase() {
            *b -= b'a' - b'A';
        }
    }
}

// Вправа 5 (★★): скільки полів у рядку, розділених символом sep.
// count_fields("ALT=1;BAT=2;GPS=1", ';') == 3, count_fields("", ';') == 0,
// count_fields("a;;b", ';') == 3 (порожнє поле теж поле).
fn count_fields(line: &str, sep: char) -> usize {
    if line.is_empty() {
        0
    } else {
        line.split(sep).count()
    }
}

// Вправа 6 (★★): скопіювати байти src у буфер dst фіксованого розміру.
// Скопіюй скільки влізе. Поверни кількість скопійованих байтів.
// Підказка: dst[..n].copy_from_slice(&src[..n]), де n = менше з двох довжин.
// (Спробуй скопіювати без обрізання - copy_from_slice на зрізах різної довжини панікує.)
fn copy_bounded(dst: &mut [u8], src: &[u8]) -> usize {
    let n = dst.len().min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
    n
}

// Вправа 7 (★★★): розібрати відсоток заряду з рядка СТРОГО.
// Рядок має містити тільки ціле число 0..=100 (без пробілів і зайвих символів).
// Успіх - Some(число), інакше None. Підказка: text.parse::<u8>() повертає Result;
// .ok() перетворює його в Option.
fn parse_percent(text: &str) -> Option<u8> {
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return None; // parse::<u8>() приймає і "+5", а нам треба лише цифри
    }
    text.parse::<u8>().ok().filter(|&p| p <= 100)
}

// Вправа 8 (★★): дістати поле з номером index з NMEA-рядка (поля через кому).
// nmea_field("$GPGGA,123519,4807.038,N", 2) == Some("4807.038"). Немає поля - None.
// Підказка: line.split(',') дає поля по одному, .nth(index) - потрібне.
// Результат - &str, що посилається ВСЕРЕДИНУ line: нічого не копіюється.
fn nmea_field(line: &str, index: usize) -> Option<&str> {
    line.split(',').nth(index)
}

// Вправа 9 (★★★): обрізати рядок до max_chars СИМВОЛІВ (не байтів!) і повернути новий String.
// truncate_chars("Дрон-розвідник", 4) == "Дрон". Підказка: text.chars().take(n).collect().
// Чому не &text[..4]? Спробуй - і прочитай повідомлення паніки.
fn truncate_chars(text: &str, max_chars: usize) -> String {
    text.chars().take(max_chars).collect()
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

    check(index_of_max(&[3, 9, 2, 9, 1]) == Some(1), "index_of_max([3,9,2,9,1]) == Some(1)");
    check(index_of_max(&[-5, -2, -8]) == Some(1), "index_of_max([-5,-2,-8]) == Some(1)");
    check(index_of_max(&[]).is_none(), "index_of_max([]) == None");

    let cells = [4.1, 3.6, 3.75, 3.2];
    check(count_below(&cells, 3.7) == 2, "count_below(4 банки, 3.7) == 2");
    check(count_below(&cells, 3.0) == 0, "count_below(4 банки, 3.0) == 0");

    let raw = [5, -3, 120, 40, 999, 0];
    let mut out = [0; 6];
    let n = filter_range(&raw, 0, 150, &mut out);
    check(n == 4 && out[..4] == [5, 120, 40, 0], "filter_range(.., 0, 150) -> [5, 120, 40, 0]");
    let mut small = [0; 2];
    let n = filter_range(&raw, 0, 150, &mut small);
    check(n == 2 && small == [5, 120], "filter_range у буфер на 2 -> [5, 120]");
    check(filter_range(&[], 0, 150, &mut out) == 0, "filter_range(порожній) == 0");

    let mut s1 = *b"gps lost, alt=35m"; // масив байтів
    to_upper_ascii(&mut s1);
    check(&s1 == b"GPS LOST, ALT=35M", "to_upper_ascii(\"gps lost, alt=35m\")");
    let mut s2: [u8; 0] = [];
    to_upper_ascii(&mut s2);
    check(s2.is_empty(), "to_upper_ascii(\"\")");

    check(count_fields("ALT=1;BAT=2;GPS=1", ';') == 3, "count_fields(3 поля) == 3");
    check(count_fields("", ';') == 0, "count_fields(\"\") == 0");
    check(count_fields("a;;b", ';') == 3, "count_fields(\"a;;b\") == 3");
    check(count_fields("single", ';') == 1, "count_fields(\"single\") == 1");

    let mut dst = [0u8; 5];
    check(copy_bounded(&mut dst, b"SKY") == 3 && &dst[..3] == b"SKY", "copy_bounded(\"SKY\" у 5 байт) == 3");
    check(copy_bounded(&mut dst, b"SKY-1234") == 5 && &dst == b"SKY-1", "copy_bounded(\"SKY-1234\" у 5 байт) обрізано");

    check(parse_percent("87") == Some(87), "parse_percent(\"87\") == Some(87)");
    check(parse_percent("0") == Some(0), "parse_percent(\"0\") == Some(0)");
    check(parse_percent("").is_none(), "parse_percent(\"\") == None");
    check(parse_percent("8x").is_none(), "parse_percent(\"8x\") == None");
    check(parse_percent("101").is_none(), "parse_percent(\"101\") == None");
    check(parse_percent("-5").is_none(), "parse_percent(\"-5\") == None");
    check(parse_percent("300").is_none(), "parse_percent(\"300\") == None (не влазить в u8)");

    let gga = "$GPGGA,123519,4807.038,N";
    check(nmea_field(gga, 0) == Some("$GPGGA"), "nmea_field(0) == $GPGGA");
    check(nmea_field(gga, 2) == Some("4807.038"), "nmea_field(2) == 4807.038");
    check(nmea_field(gga, 9).is_none(), "nmea_field(9) == None");

    check(truncate_chars("Дрон-розвідник", 4) == "Дрон", "truncate_chars(\"Дрон-розвідник\", 4) == \"Дрон\"");
    check(truncate_chars("SKY", 10) == "SKY", "truncate_chars(\"SKY\", 10) == \"SKY\"");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

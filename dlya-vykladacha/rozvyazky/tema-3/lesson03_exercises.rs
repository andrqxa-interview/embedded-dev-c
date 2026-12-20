// Тема 3, урок 3. Розв'язки вправ: конфіг Cargo, PLL, швидкість UART, час роботи.
// Збірка: rustc --edition 2024 lesson03_exercises.rs && ./lesson03_exercises

// Вправа 1 (★★): розібрати рядок .cargo/config.toml виду `target = "thumbv7em-none-eabihf"`.
// Якщо рядок має вигляд <ключ> = "<значення>" і ключ дорівнює key - поверни значення без лапок
// (пробіли навколо ключа, '=' і лапок - не важливі). Інакше (інший ключ, коментар '#',
// секція [build], немає '=' або лапок) - None.
// Підказка: line.split_once('='), str::trim(), strip_prefix('"') / strip_suffix('"').
fn toml_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let (k, v) = line.split_once('=')?;
    if k.trim() != key {
        return None;
    }
    v.trim().strip_prefix('"')?.strip_suffix('"')
}

// Вправа 2 (★★): частота SYSCLK з PLL STM32F4 (як у board::config()):
//   f_vco_in = f_in / M,  f_vco = f_vco_in * N,  SYSCLK = f_vco / P.
// Обмеження F446 (даташит): f_vco_in 1..2 МГц, f_vco 100..432 МГц, P лише 2, 4, 6 або 8,
// SYSCLK не більше 180 МГц, M 2..63, N 50..432. Якщо щось порушено - поверни 0.
fn pll_sysclk_hz(f_in_hz: u32, m: u32, n: u32, p: u32) -> u32 {
    if !(2..=63).contains(&m) || !(50..=432).contains(&n) || ![2, 4, 6, 8].contains(&p) {
        return 0;
    }
    let vco_in = f_in_hz / m;
    if !(1_000_000..=2_000_000).contains(&vco_in) {
        return 0;
    }
    let vco = u64::from(vco_in) * u64::from(n);
    if !(100_000_000..=432_000_000).contains(&vco) {
        return 0;
    }
    let sysclk = (vco / u64::from(p)) as u32;
    if sysclk <= 180_000_000 { sysclk } else { 0 }
}

// Вправа 3 (★): UART 8N1 передає кожен байт як 10 бітів (старт + 8 даних + стоп).
// Скільки байтів за секунду при швидкості baud?
fn bytes_per_second(baud: u32) -> u32 {
    baud / 10
}

// Вправа 4 (★★): скільки мікросекунд займе передача length символів на швидкості baud
// (ціле, відкидаючи дріб). Якщо baud == 0 - поверни 0. Стільки "висить" blocking_write.
// Увага: length * 10 * 1 000 000 у u32 переповниться - рахуй у u64.
fn send_time_us(length: u32, baud: u32) -> u32 {
    if baud == 0 {
        return 0;
    }
    (u64::from(length) * 10 * 1_000_000 / u64::from(baud)) as u32
}

// Вправа 5 (★★★): перетворити Instant::now().as_millis() (мілісекунди від старту) на рядок
// "гг:хх:сс" (години можуть бути > 24, тоді більше двох цифр не обрізай). format! з {:02}.
fn uptime_text(ms: u64) -> String {
    let s = ms / 1000;
    format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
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
        toml_value(r#"target = "thumbv7em-none-eabihf""#, "target") == Some("thumbv7em-none-eabihf"),
        "1: target",
    );
    check(
        toml_value(r#"  runner="probe-rs run --chip STM32F446RETx"  "#, "runner")
            == Some("probe-rs run --chip STM32F446RETx"),
        "1: без пробілів навколо '=', пробіли всередині значення лишаються",
    );
    check(
        toml_value(r#"DEFMT_LOG = "info""#, "DEFMT_LOG") == Some("info"),
        "1: DEFMT_LOG",
    );
    check(
        toml_value(r#"target = "thumbv7em-none-eabihf""#, "runner").is_none(),
        "1: інший ключ -> None",
    );
    check(
        toml_value(r#"# target = "thumbv6m-none-eabi""#, "target").is_none(),
        "1: коментар -> None",
    );
    check(toml_value("[build]", "target").is_none(), "1: секція без '=' -> None");
    check(
        toml_value("target = thumbv7em", "target").is_none(),
        "1: значення без лапок -> None",
    );

    check(
        pll_sysclk_hz(16_000_000, 8, 168, 4) == 84_000_000,
        "2: HSI 16 МГц, M8 N168 P4 = 84 МГц (наш варіант)",
    );
    check(
        pll_sysclk_hz(16_000_000, 8, 180, 2) == 180_000_000,
        "2: M8 N180 P2 = 180 МГц (максимум)",
    );
    check(
        pll_sysclk_hz(16_000_000, 8, 216, 2) == 0,
        "2: 216 МГц - більше за 180 -> 0",
    );
    check(
        pll_sysclk_hz(16_000_000, 4, 100, 4) == 0,
        "2: f_vco_in = 4 МГц - поза 1..2 МГц -> 0",
    );
    check(pll_sysclk_hz(16_000_000, 16, 336, 3) == 0, "2: P = 3 не буває -> 0");
    check(
        pll_sysclk_hz(8_000_000, 4, 168, 4) == 84_000_000,
        "2: від 8 МГц ST-LINK (HSE): M4 N168 P4",
    );

    check(bytes_per_second(115_200) == 11_520, "3: 115200 бод = 11520 байт/с");
    check(bytes_per_second(9600) == 960, "3: 9600 бод (GPS) = 960 байт/с");

    check(send_time_us(50, 115_200) == 4340, "4: 50 символів на 115200 ~ 4.3 мс");
    check(
        send_time_us(80, 9600) == 83_333,
        "4: 80 символів на 9600 ~ 83 мс (це довго!)",
    );
    check(send_time_us(10, 0) == 0, "4: baud 0 -> 0");

    check(uptime_text(0) == "00:00:00", "5: 0 мс");
    check(uptime_text(3_723_000) == "01:02:03", "5: 1 год 2 хв 3 с");
    check(uptime_text(59_999) == "00:00:59", "5: 59.999 с - ще 59 секунд");
    check(uptime_text(90_000_000) == "25:00:00", "5: 25 годин");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

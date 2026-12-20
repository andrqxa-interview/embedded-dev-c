// Тема 3, урок 2. Розв'язки вправ: такти, пам'ять мікроконтролера, імена пінів Nucleo.
// Збірка: rustc --edition 2024 lesson02_exercises.rs && ./lesson02_exercises

fn near(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
}

// Вправа 1 (★): тривалість одного такту в наносекундах.
// 1 секунда = 1 000 000 000 нс. Такт = 1e9 / частота_Гц. Якщо частота <= 0 - поверни 0.
fn cycle_ns(freq_hz: f64) -> f64 {
    if freq_hz <= 0.0 {
        return 0.0;
    }
    1e9 / freq_hz
}

// Вправа 2 (★): скільки тактів процесор робить за period_ms мілісекунд.
// Увага: хвилина на 180 МГц - 10.8 мільярда, у 32 біти не влазить, тому результат u64.
// Підказка: u64::from(period_ms) - перетворення без втрат.
fn cycles_in(freq_hz: u64, period_ms: u32) -> u64 {
    freq_hz * u64::from(period_ms) / 1000
}

// Вправа 3 (★★): відсоток використаної пам'яті (як у звіті cargo size / probe-rs), 0..100+.
// used і total - у байтах. Якщо total == 0 - поверни 0.
fn usage_percent(used: u32, total: u32) -> f64 {
    if total == 0 {
        return 0.0;
    }
    100.0 * f64::from(used) / f64::from(total)
}

// Вправа 4 (★★): чи влізе прошивка в мікроконтролер.
// Flash і RAM задані в кілобайтах (1 КБ = 1024 байти). Поверни true, якщо
// flash_used <= flash_kb * 1024 І ram_used <= ram_kb * 1024.
fn firmware_fits(flash_used: u32, ram_used: u32, flash_kb: u32, ram_kb: u32) -> bool {
    flash_used <= flash_kb * 1024 && ram_used <= ram_kb * 1024
}

// Вправа 5 (★★★): Arduino-назва піна Nucleo-F446RE -> справжній пін STM32.
// D2=PA10 D3=PB3 D4=PB5 D5=PB4 D6=PB10 D7=PA8 D8=PA9 D9=PC7
// D10=PB6 D11=PA7 D12=PA6 D13=PA5 D14=PB9 D15=PB8 A0=PA0 A1=PA1 A2=PA4 A3=PB0 A4=PC1 A5=PC0.
// D0 і D1 зайняті ST-LINK (USART2) - для них, як і для невідомих назв, поверни "?".
// Підказка: match по рядку або масив пар [("D2", "PA10"), ...] + .iter().find().
fn nucleo_pin(arduino_name: &str) -> &'static str {
    match arduino_name {
        "D2" => "PA10",
        "D3" => "PB3",
        "D4" => "PB5",
        "D5" => "PB4",
        "D6" => "PB10",
        "D7" => "PA8",
        "D8" => "PA9",
        "D9" => "PC7",
        "D10" => "PB6",
        "D11" => "PA7",
        "D12" => "PA6",
        "D13" => "PA5",
        "D14" => "PB9",
        "D15" => "PB8",
        "A0" => "PA0",
        "A1" => "PA1",
        "A2" => "PA4",
        "A3" => "PB0",
        "A4" => "PC1",
        "A5" => "PC0",
        _ => "?",
    }
}

// Вправа 6 (★★): у регістрах GPIO (урок 8) пін задається ДВОМА речами: портом (GPIOA, GPIOB...)
// і маскою 1 << n (пін 5 = 0x0020). Розбери рядок "PA5" / "PC13" на (буква порту 'A'..'H', маска).
// Номер 0..15. Поверни None, якщо формат неправильний: не 'P', буква поза A..H,
// немає цифр, номер > 15 або після цифр щось є.
// Підказка: name.strip_prefix('P'), chars().next(), &rest[1..].parse::<u8>().
fn pin_mask(name: &str) -> Option<(char, u16)> {
    let rest = name.strip_prefix('P')?;
    let port = rest.chars().next()?;
    if !('A'..='H').contains(&port) {
        return None;
    }
    let digits = &rest[1..];
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u8 = digits.parse().ok()?;
    if n > 15 {
        return None;
    }
    Some((port, 1 << n))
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
        near(cycle_ns(84e6), 11.905, 1e-3),
        "1: такт на 84 МГц (наша частота) ~ 11.9 нс",
    );
    check(
        near(cycle_ns(180e6), 5.5556, 1e-3),
        "1: такт на 180 МГц (максимум F446) ~ 5.56 нс",
    );
    check(cycle_ns(0.0) == 0.0, "1: частота 0 -> 0");

    check(cycles_in(84_000_000, 1) == 84_000, "2: 84 МГц за 1 мс = 84 000 тактів");
    check(cycles_in(16_000_000, 1000) == 16_000_000, "2: 16 МГц за 1 с");
    check(
        cycles_in(180_000_000, 60_000) == 10_800_000_000,
        "2: хвилина на 180 МГц (не влазить у 32 біти!)",
    );

    check(
        near(usage_percent(26214, 524288), 5.0, 0.01),
        "3: 26214 з 512 КБ Flash ~ 5%",
    );
    check(
        near(usage_percent(2048, 2048), 100.0, 1e-9),
        "3: Arduino Uno: 2 КБ з 2 КБ = 100%",
    );
    check(usage_percent(10, 0) == 0.0, "3: total 0 -> 0");

    check(firmware_fits(30000, 3000, 512, 128), "4: маленька прошивка в F446");
    check(
        !firmware_fits(30000, 3000, 32, 2),
        "4: та сама прошивка в Arduino Uno - RAM не вистачить",
    );
    check(
        firmware_fits(512 * 1024, 128 * 1024, 512, 128),
        "4: рівно впритул - влазить",
    );
    check(
        !firmware_fits(512 * 1024 + 1, 0, 512, 128),
        "4: на 1 байт більше Flash - ні",
    );

    check(nucleo_pin("D13") == "PA5", "5: D13 = PA5 (світлодіод LD2)");
    check(nucleo_pin("D14") == "PB9", "5: D14 = PB9 (I2C SDA)");
    check(nucleo_pin("A0") == "PA0", "5: A0 = PA0");
    check(nucleo_pin("D2") == "PA10", "5: D2 = PA10");
    check(nucleo_pin("D0") == "?", "5: D0 - зайнятий ST-LINK, '?'");
    check(nucleo_pin("X7") == "?", "5: невідома назва -> '?'");

    check(pin_mask("PA5") == Some(('A', 0x0020)), "6: PA5 -> GPIOA, маска 0x0020");
    check(
        pin_mask("PC13") == Some(('C', 0x2000)),
        "6: PC13 -> GPIOC, 0x2000 (кнопка B1)",
    );
    check(pin_mask("PB0") == Some(('B', 0x0001)), "6: PB0 -> 0x0001");
    check(pin_mask("PA16").is_none(), "6: PA16 - такого піна немає");
    check(pin_mask("D13").is_none(), "6: Arduino-назва - не формат STM32");
    check(
        pin_mask("PZ1").is_none()
            && pin_mask("PA").is_none()
            && pin_mask("PA5x").is_none()
            && pin_mask("PA+5").is_none(),
        "6: інші помилки формату",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

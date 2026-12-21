// Тема 3, урок 13. Розв'язки вправ: тайм-аут IWDG, причина скидання, стан датчика, логування.
// Збірка: rustc --edition 2024 lesson13_exercises.rs && ./lesson13_exercises

const PRESCALERS: [u32; 7] = [4, 8, 16, 32, 64, 128, 256];

// Вправа 1 (★★): тайм-аут незалежного watchdog (IWDG) STM32 у мілісекундах.
// IWDG рахує від LSI ~32 кГц: тайм-аут = (reload + 1) * prescaler / 32000 с.
// prescaler - 4, 8, 16, 32, 64, 128, 256 (PRESCALERS); інше -> 0.0.
fn iwdg_timeout_ms(prescaler: u32, reload: u32) -> f64 {
    if !PRESCALERS.contains(&prescaler) {
        return 0.0;
    }
    f64::from(reload + 1) * f64::from(prescaler) / 32.0
}

// Вправа 2 (★★★): підібрати НАЙМЕНШИЙ дільник з PRESCALERS, при якому потрібний тайм-аут влазить
// у reload <= 4095: reload = timeout_ms * 32 / prescaler - 1 (цілочисельно, у u64).
// Поверни Some((prescaler, reload)). Якщо timeout_ms == 0 або не влазить навіть з 256 - None.
// (Те саме робить IndependentWatchdog::new в embassy-stm32, лише в мікросекундах.)
fn choose_iwdg(timeout_ms: u32) -> Option<(u32, u32)> {
    if timeout_ms == 0 {
        return None;
    }
    PRESCALERS.iter().find_map(|&psc| {
        let reload = u64::from(timeout_ms) * 32 / u64::from(psc) - 1;
        (reload <= 4095).then_some((psc, reload as u32))
    })
}

// Вправа 3 (★★): причина скидання з регістра RCC_CSR (його читає pac::RCC.csr()).
// Біти: 31 LPWRRSTF, 30 WWDGRSTF, 29 IWDGRSTF, 28 SFTRSTF, 27 PORRSTF, 26 PINRSTF, 25 BORRSTF.
// (У PAC embassy два з них звуться інакше: wdgrstf() - це IWDGRSTF, padrstf() - це PINRSTF.)
// Поверни найважливішу причину в такому порядку перевірки: "IWDG", "WWDG", "SOFTWARE", "LOWPOWER",
// "POWER_ON" (PORRSTF або BORRSTF), "PIN"; якщо жодного біта - "UNKNOWN".
// Порядок важливий: при будь-якому скиданні від watchdog чи програми теж встановлюється PINRSTF.
fn reset_cause(csr: u32) -> &'static str {
    let bit = |n: u32| csr & (1 << n) != 0;
    if bit(29) {
        "IWDG"
    } else if bit(30) {
        "WWDG"
    } else if bit(28) {
        "SOFTWARE"
    } else if bit(31) {
        "LOWPOWER"
    } else if bit(27) || bit(25) {
        "POWER_ON"
    } else if bit(26) {
        "PIN"
    } else {
        "UNKNOWN"
    }
}

// Вправа 4 (★): перевірка правдоподібності показів барометра: від 30000 до 110000 Па (не включно).
fn pressure_plausible(pa: f64) -> bool {
    pa > 30_000.0 && pa < 110_000.0
}

// Вправа 5 (★★): стан датчика за результатами читань.
// update(read_ok): якщо read_ok - fails = 0, стан Ok. Якщо ні - fails += 1, стан Degraded,
// а коли fails >= fail_limit - Failed. Поверни новий стан (і збережи його в self.state).
#[derive(Clone, Copy, PartialEq, Debug)]
enum SensorState {
    Ok,
    Degraded,
    Failed,
}

struct SensorHealth {
    fail_limit: u32,
    fails: u32,
    state: SensorState,
}

impl SensorHealth {
    fn update(&mut self, read_ok: bool) -> SensorState {
        if read_ok {
            self.fails = 0;
            self.state = SensorState::Ok;
        } else {
            self.fails += 1;
            self.state = if self.fails >= self.fail_limit {
                SensorState::Failed
            } else {
                SensorState::Degraded
            };
        }
        self.state
    }
}

// Вправа 6 (★): рівні логу. Чи друкувати повідомлення рівня level, якщо поріг threshold?
// Друкуємо все, що не нижче порога. Підказка: derive(PartialOrd) порівнює варіанти в порядку оголошення.
// (defmt робить це під час компіляції: DEFMT_LOG=info просто не вкладає debug! у прошивку.)
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

fn should_log(level: Level, threshold: Level) -> bool {
    level >= threshold
}

// Вправа 7 (★★): рядок логу у форматі "[    12.345] WARN: текст" - секунди шириною 6 символів,
// крапка, мілісекунди 3 цифри з нулями. Назви рівнів: DEBUG, INFO, WARN, ERROR.
// Підказка: format!("{:6}.{:03}", ...).
fn format_log(level: Level, ms: u32, text: &str) -> String {
    let name = match level {
        Level::Debug => "DEBUG",
        Level::Info => "INFO",
        Level::Warn => "WARN",
        Level::Error => "ERROR",
    };
    format!("[{:6}.{:03}] {name}: {text}", ms / 1000, ms % 1000)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9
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
        near(iwdg_timeout_ms(32, 3999), 4000.0),
        "1: дільник 32, reload 3999 -> 4 с",
    );
    check(
        near(iwdg_timeout_ms(64, 1999), 4000.0),
        "1: дільник 64, reload 1999 -> теж 4 с",
    );
    check(near(iwdg_timeout_ms(4, 0), 0.125), "1: мінімум 0.125 мс");
    check(near(iwdg_timeout_ms(256, 4095), 32768.0), "1: максимум ~32.8 с");
    check(
        iwdg_timeout_ms(0, 100) == 0.0 && iwdg_timeout_ms(12, 100) == 0.0,
        "1: неправильний дільник -> 0",
    );

    check(
        choose_iwdg(4000) == Some((32, 3999)),
        "2: 4 с -> дільник 32, reload 3999",
    );
    check(choose_iwdg(100) == Some((4, 799)), "2: 100 мс -> дільник 4");
    check(choose_iwdg(32768) == Some((256, 4095)), "2: 32.768 с - рівно максимум");
    check(choose_iwdg(40000).is_none(), "2: 40 с - забагато -> None");
    check(choose_iwdg(0).is_none(), "2: 0 -> None");

    check(reset_cause(0x2400_0000) == "IWDG", "3: IWDGRSTF + PINRSTF -> IWDG");
    check(
        reset_cause(0x0C00_0000) == "POWER_ON",
        "3: PORRSTF + PINRSTF -> увімкнення живлення",
    );
    check(reset_cause(0x0400_0000) == "PIN", "3: лише PINRSTF -> кнопка RESET");
    check(reset_cause(0x1400_0000) == "SOFTWARE", "3: SFTRSTF -> SCB::sys_reset()");
    check(reset_cause(0) == "UNKNOWN", "3: прапорці вже скинуті -> UNKNOWN");

    check(pressure_plausible(101_325.0), "4: нормальний тиск");
    check(!pressure_plausible(0.0), "4: 0 Па - датчик відвалився");
    check(!pressure_plausible(1.0e6), "4: 1 МПа - сміття з шини");

    let mut h = SensorHealth {
        fail_limit: 3,
        fails: 0,
        state: SensorState::Ok,
    };
    check(h.update(true) == SensorState::Ok, "5: добре читання -> Ok");
    check(h.update(false) == SensorState::Degraded, "5: 1 збій -> Degraded");
    check(h.update(false) == SensorState::Degraded, "5: 2 збої -> Degraded");
    check(h.update(false) == SensorState::Failed, "5: 3 збої поспіль -> Failed");
    check(
        h.update(true) == SensorState::Ok && h.fails == 0,
        "5: відновився -> Ok, лічильник скинуто",
    );
    check(
        h.update(false) == SensorState::Degraded && h.state == SensorState::Degraded,
        "5: після відновлення лічимо заново",
    );

    check(
        should_log(Level::Error, Level::Info) && should_log(Level::Info, Level::Info),
        "6: ERROR і INFO при порозі INFO",
    );
    check(!should_log(Level::Debug, Level::Info), "6: DEBUG при порозі INFO - ні");

    check(
        format_log(Level::Warn, 12345, "GPS lost") == "[    12.345] WARN: GPS lost",
        "7: WARN",
    );
    check(
        format_log(Level::Error, 7, "x") == "[     0.007] ERROR: x",
        "7: мілісекунди з нулями",
    );
    check(
        format_log(Level::Debug, 100_000_000, "y") == "[100000.000] DEBUG: y",
        "7: шість цифр секунд",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

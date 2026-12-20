// Тема 3, урок 7. Розв'язки вправ: час через переповнення, неблокуючі таймери, обробник кнопки, NVIC.
// Збірка: rustc --edition 2024 lesson07_exercises.rs && ./lesson07_exercises

fn near(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() <= eps
}

// Вправа 1 (★): скільки мс минуло від start_ms до now_ms (32-бітний лічильник мілісекунд, як
// HAL_GetTick() у C). Через ~49.7 доби він переповнюється (після 4294967295 іде 0).
// У Rust `now_ms - start_ms` при переповненні ПАНІКУЄ (у debug-збірці) - потрібне віднімання "по колу":
// now_ms.wrapping_sub(start_ms).
fn elapsed_ms(start_ms: u32, now_ms: u32) -> u32 {
    now_ms.wrapping_sub(start_ms)
}

// Вправа 2 (★★): чи настав час (минуло щонайменше interval_ms)? НЕ пиши now >= start + interval -
// при переповненні це зламається. Використай elapsed_ms().
fn is_time_up(start_ms: u32, now_ms: u32, interval_ms: u32) -> bool {
    elapsed_ms(start_ms, now_ms) >= interval_ms
}

// Вправа 3 (★★): неблокуючий періодичний таймер.
// due: якщо минуло >= period_ms від last_ms - last_ms += period_ms (без "дрейфу") і true.
// (В embassy те саме робить Ticker::every(..) - з .await замість опитування.)
struct Every {
    period_ms: u32,
    last_ms: u32,
}

impl Every {
    fn due(&mut self, now_ms: u32) -> bool {
        if elapsed_ms(self.last_ms, now_ms) >= self.period_ms {
            self.last_ms = self.last_ms.wrapping_add(self.period_ms);
            return true;
        }
        false
    }
}

// Вправа 4 (★★): скільки разів спрацює таймер з періодом period_ms, якщо головний цикл
// викликається кожну 1 мс від 0 до total_ms включно (last_ms = 0 на старті). Використай Every.
fn count_runs(period_ms: u32, total_ms: u32) -> usize {
    let mut e = Every { period_ms, last_ms: 0 };
    (0..=total_ms).filter(|&t| e.due(t)).count()
}

// Вправа 5 (★★★): логіка обробника кнопки - фільтр і лічильник.
// on_edge(now) викликається на кожен фронт. Подію приймаємо, лише якщо з попередньої ПРИЙНЯТОЇ
// минуло >= debounce_ms (перша подія приймається завжди - для цього last_accepted_ms: Option).
// Прийнята подія: count += 1, last_accepted_ms = Some(now), flag = true.
// take_event() - "головний цикл": якщо flag - скидає його і повертає true, інакше false.
struct ButtonIsr {
    debounce_ms: u32,
    last_accepted_ms: Option<u32>,
    count: u32,
    flag: bool,
}

impl ButtonIsr {
    fn new(debounce_ms: u32) -> Self {
        Self {
            debounce_ms,
            last_accepted_ms: None,
            count: 0,
            flag: false,
        }
    }

    fn on_edge(&mut self, now_ms: u32) {
        if let Some(last) = self.last_accepted_ms
            && elapsed_ms(last, now_ms) < self.debounce_ms
        {
            return;
        }
        self.last_accepted_ms = Some(now_ms);
        self.count += 1;
        self.flag = true;
    }

    fn take_event(&mut self) -> bool {
        std::mem::take(&mut self.flag)
    }
}

// Вправа 6 (★★): яке переривання NVIC обслуговує лінію EXTI для піна номер pin (0..15)?
// У STM32F4: лінії 0..4 мають окремі вектори "EXTI0".."EXTI4", 5..9 - спільний "EXTI9_5",
// 10..15 - спільний "EXTI15_10". Інше -> "?".
// (Тому для B1 = PC13 ми прив'язуємо обробник до EXTI15_10 у bind_interrupts!.)
fn exti_irq_name(pin: u8) -> &'static str {
    match pin {
        0 => "EXTI0",
        1 => "EXTI1",
        2 => "EXTI2",
        3 => "EXTI3",
        4 => "EXTI4",
        5..=9 => "EXTI9_5",
        10..=15 => "EXTI15_10",
        _ => "?",
    }
}

// Вправа 7 (★): частота переривань таймера:
// f = f_таймера / ((PSC + 1) * (ARR + 1)), у герцах (дробове число).
fn timer_irq_hz(timer_clock_hz: u32, psc: u32, arr: u32) -> f64 {
    f64::from(timer_clock_hz) / ((f64::from(psc) + 1.0) * (f64::from(arr) + 1.0))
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

    check(elapsed_ms(1000, 1500) == 500, "1: звичайний випадок");
    check(
        elapsed_ms(4_294_967_000, 200) == 496,
        "1: через переповнення лічильника",
    );
    check(elapsed_ms(7, 7) == 0, "1: нуль");

    check(is_time_up(0, 1000, 1000), "2: рівно інтервал");
    check(!is_time_up(0, 999, 1000), "2: ще ні");
    check(
        is_time_up(4_294_967_000, 800, 1000),
        "2: інтервал через переповнення - вже так",
    );
    check(!is_time_up(4_294_967_000, 100, 1000), "2: через переповнення - ще ні");

    let mut e = Every {
        period_ms: 100,
        last_ms: 0,
    };
    check(!e.due(50), "3: 50 мс - рано");
    check(e.due(100) && e.last_ms == 100, "3: 100 мс - так, last_ms = 100");
    check(!e.due(150), "3: 150 мс - ні");
    check(
        e.due(230) && e.last_ms == 200,
        "3: 230 мс - так, last_ms = 200 (без дрейфу)",
    );

    check(count_runs(250, 1000) == 4, "4: 250 мс за 1 с - 4 рази");
    check(count_runs(1000, 999) == 0, "4: за 999 мс період 1 с не настав");
    check(count_runs(3, 10) == 3, "4: період 3 мс за 10 мс");

    let mut b = ButtonIsr::new(50);
    check(!b.take_event(), "5: подій ще немає");
    b.on_edge(10);
    b.on_edge(12);
    b.on_edge(30);
    check(b.count == 1, "5: дребезг 10/12/30 мс - одна подія");
    check(b.take_event() && !b.take_event(), "5: подія забирається рівно один раз");
    b.on_edge(70);
    check(b.count == 2 && b.take_event(), "5: через 60 мс - нова подія");
    let mut first = ButtonIsr::new(50);
    first.on_edge(5);
    check(
        first.count == 1,
        "5: перша подія на 5 мс приймається (last_accepted_ms = None)",
    );

    check(exti_irq_name(13) == "EXTI15_10", "6: PC13 (кнопка B1) -> EXTI15_10");
    check(exti_irq_name(0) == "EXTI0", "6: пін 0 -> власний вектор");
    check(exti_irq_name(7) == "EXTI9_5", "6: пін 7 -> EXTI9_5");
    check(exti_irq_name(16) == "?", "6: пін 16 -> ?");

    check(
        near(timer_irq_hz(84_000_000, 8399, 999), 10.0, 1e-9),
        "7: TIM6 з уроку: 10 Гц",
    );
    check(near(timer_irq_hz(84_000_000, 83, 999), 1000.0, 1e-9), "7: 1 кГц");
    check(
        near(timer_irq_hz(84_000_000, 0, 65535), 1281.7, 0.1),
        "7: без подільника, ARR максимум",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

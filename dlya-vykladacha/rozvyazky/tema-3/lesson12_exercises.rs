// Тема 3, урок 12. Розв'язки вправ: тіки, пам'ять задач, планувальник, черга, пріоритети переривань.
// Збірка: rustc --edition 2024 lesson12_exercises.rs && ./lesson12_exercises

// Вправа 1 (★): мілісекунди в тіки при частоті tick_hz (тіків за секунду):
// ticks = ms * tick_hz / 1000 (дріб відкидається; рахуй у u64, щоб не переповнилось).
// embassy-time у нас тікає 32768 разів на секунду (фіча tick-hz-32_768), FreeRTOS зазвичай - 1000.
fn ms_to_ticks(ms: u32, tick_hz: u32) -> u64 {
    u64::from(ms) * u64::from(tick_hz) / 1000
}

// Вправа 2 (★): у RTOS з окремими стеками (FreeRTOS, ChibiOS) кожна задача має свій стек.
// xTaskCreate приймає розмір стека в СЛОВАХ (на STM32 слово = 4 байти). Скільки байтів RAM з'їдять
// задачі зі стеками stack_words, якщо на кожну ще tcb_bytes (службова структура задачі TCB)?
// (В embassy окремих стеків немає: задача - це статичний стан async fn, його розмір видно в llvm-nm.)
fn tasks_ram_bytes(stack_words: &[u32], tcb_bytes: u32) -> u32 {
    stack_words.iter().map(|w| w * 4 + tcb_bytes).sum()
}

// Вправа 3 (★★): яку задачу запустить планувальник: серед ГОТОВИХ (ready == true) - з найбільшим
// пріоритетом; якщо таких кілька - першу в списку. Нікого немає - None (ядро спить у WFE / idle).
struct TaskInfo {
    name: &'static str,
    priority: u8,
    ready: bool,
}

fn pick_task(tasks: &[TaskInfo]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (i, t) in tasks.iter().enumerate() {
        if t.ready && best.is_none_or(|b| t.priority > tasks[b].priority) {
            best = Some(i);
        }
    }
    best
}

// Вправа 4 (★★): черга фіксованого розміру (як Channel<_, i32, 4> в embassy-sync) - на масиві.
// try_send(v): якщо черга повна - Err(v) (значення повертається назад, як у Channel::try_send),
// інакше покласти в хвіст. try_receive(): якщо порожня - None, інакше забрати з голови (FIFO).
// Хвіст = (head + count) % QUEUE_LEN.
const QUEUE_LEN: usize = 4;

#[derive(Default)]
struct IntQueue {
    items: [i32; QUEUE_LEN],
    head: usize,  // звідки читати
    count: usize, // скільки зараз елементів
}

impl IntQueue {
    fn try_send(&mut self, value: i32) -> Result<(), i32> {
        if self.count == QUEUE_LEN {
            return Err(value);
        }
        self.items[(self.head + self.count) % QUEUE_LEN] = value;
        self.count += 1;
        Ok(())
    }

    fn try_receive(&mut self) -> Option<i32> {
        if self.count == 0 {
            return None;
        }
        let v = self.items[self.head];
        self.head = (self.head + 1) % QUEUE_LEN;
        self.count -= 1;
        Some(v)
    }
}

// Вправа 5 (★★★): змоделювати витісняльний планувальник на total_ticks тіків.
// Кожна задача "прокидається" на тіках, кратних її period (0, period, 2*period...): pending += 1.
// На кожному тіку (після пробудження) виконується ОДНА одиниця роботи задачі з найбільшим
// пріоритетом серед тих, у кого pending > 0 (рівні пріоритети - перша в списку), pending -= 1.
// Поверни рядок: на кожен тік - перша літера імені задачі, що працювала, або '.' якщо ніхто.
struct PeriodicTask {
    name: &'static str,
    period: u32,
    priority: u8,
}

fn simulate(tasks: &[PeriodicTask], total_ticks: u32) -> String {
    let mut pending = vec![0u32; tasks.len()];
    let mut out = String::new();
    for tick in 0..total_ticks {
        for (p, t) in pending.iter_mut().zip(tasks) {
            if tick.is_multiple_of(t.period) {
                *p += 1;
            }
        }
        let mut best: Option<usize> = None;
        for (i, t) in tasks.iter().enumerate() {
            if pending[i] > 0 && best.is_none_or(|b| t.priority > tasks[b].priority) {
                best = Some(i);
            }
        }
        match best {
            Some(i) => {
                pending[i] -= 1;
                out.push(tasks[i].name.chars().next().unwrap_or('?'));
            }
            None => out.push('.'),
        }
    }
    out
}

// Вправа 6 (★★): пріоритети переривань Cortex-M: МЕНШЕ число = ВИЩИЙ пріоритет (0 - найвищий).
// preempts(new, running): чи перерве переривання з пріоритетом new код, що зараз виконується з
// пріоритетом running? running = None - звичайний код (thread mode, main-виконавець embassy): його
// перериває будь-яке дозволене переривання. Рівний пріоритет НЕ перериває - чекає своєї черги.
// nvic_byte(p): STM32F4 зберігає лише 4 старші біти пріоритету - яке значення записати в регістр NVIC?
fn preempts(new: u8, running: Option<u8>) -> bool {
    running.is_none_or(|r| new < r)
}

fn nvic_byte(priority: u8) -> u8 {
    priority << 4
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

    check(ms_to_ticks(50, 1000) == 50, "1: 50 мс при 1000 Гц = 50 тіків");
    check(ms_to_ticks(50, 100) == 5, "1: 50 мс при 100 Гц = 5 тіків");
    check(ms_to_ticks(5, 100) == 0, "1: 5 мс при 100 Гц = 0 (менше за тік!)");
    check(
        ms_to_ticks(50, 32_768) == 1638,
        "1: 50 мс в embassy-time (32768 Гц) = 1638 тіків",
    );
    check(
        ms_to_ticks(4_000_000, 32_768) == 131_072_000,
        "1: великі числа без переповнення",
    );

    let stacks = [256, 384, 384, 128];
    check(
        tasks_ram_bytes(&stacks, 0) == 4608,
        "2: задачі FreeRTOS-версії уроку: 1152 слова = 4608 байтів",
    );
    check(tasks_ram_bytes(&stacks, 100) == 5008, "2: + TCB по 100 байтів");
    check(tasks_ram_bytes(&[], 100) == 0, "2: немає задач");

    let mut t = [
        TaskInfo {
            name: "blink",
            priority: 1,
            ready: true,
        },
        TaskInfo {
            name: "sensor",
            priority: 3,
            ready: true,
        },
        TaskInfo {
            name: "telemetry",
            priority: 1,
            ready: true,
        },
    ];
    check(
        pick_task(&t).and_then(|i| t.get(i)).map(|x| x.name) == Some("sensor"),
        "3: sensor має найвищий пріоритет",
    );
    t[1].ready = false;
    check(
        pick_task(&t) == Some(0),
        "3: sensor спить -> blink (перший з пріоритетом 1)",
    );
    t[0].ready = false;
    t[2].ready = false;
    check(pick_task(&t).is_none(), "3: усі сплять -> None");
    check(pick_task(&[]).is_none(), "3: порожній список");

    let mut q = IntQueue::default();
    check(q.try_receive().is_none(), "4: порожня черга -> None");
    check((1..=4).all(|v| q.try_send(v).is_ok()), "4: чотири елементи влізли");
    check(q.try_send(5) == Err(5), "4: п'ятий - черга повна -> Err(5)");
    check(q.try_receive() == Some(1), "4: FIFO: першим виходить 1");
    check(
        q.try_send(5).is_ok(),
        "4: звільнилось місце -> 5 влізло (хвіст загорнувся)",
    );
    let rest: Vec<i32> = std::iter::from_fn(|| q.try_receive()).take(5).collect();
    check(rest == [2, 3, 4, 5], "4: далі 2, 3, 4, 5, потім порожньо");

    let s1 = [
        PeriodicTask {
            name: "A",
            period: 2,
            priority: 2,
        },
        PeriodicTask {
            name: "B",
            period: 3,
            priority: 1,
        },
    ];
    check(simulate(&s1, 6) == "ABABA.", "5: A важливіша, B - коли A вільна");
    let s2 = [
        PeriodicTask {
            name: "A",
            period: 2,
            priority: 1,
        },
        PeriodicTask {
            name: "B",
            period: 3,
            priority: 2,
        },
    ];
    check(simulate(&s2, 6) == "BAABA.", "5: тепер B важливіша");
    let s3 = [
        PeriodicTask {
            name: "A",
            period: 1,
            priority: 1,
        },
        PeriodicTask {
            name: "B",
            period: 2,
            priority: 0,
        },
    ];
    check(simulate(&s3, 4) == "AAAA", "5: A займає все - B \"голодує\"");
    check(simulate(&[], 3) == "...", "5: немає задач -> idle");

    check(
        preempts(6, None),
        "6: виконавець на P6 перериває thread mode (main-виконавець)",
    );
    check(!preempts(6, Some(6)), "6: рівний пріоритет не перериває");
    check(preempts(2, Some(6)), "6: пріоритет 2 важливіший за 6 - перериває");
    check(!preempts(15, Some(6)), "6: найнижчий пріоритет 15 чекає");
    check(
        nvic_byte(6) == 0x60 && nvic_byte(15) == 0xF0,
        "6: у регістр NVIC - пріоритет << 4",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

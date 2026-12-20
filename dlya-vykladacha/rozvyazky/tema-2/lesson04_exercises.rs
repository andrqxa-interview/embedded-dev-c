// Урок 4. Розв'язки вправ: стек, черга, кільцевий буфер.
// Збірка: rustc --edition 2024 lesson04_exercises.rs && ./lesson04_exercises

// ---------------------------------------------------------------------------
// Вправа 1 (★). Стек номерів точок маршруту на масиві.
// push: якщо стек повний (top == STACK_CAP) - повернути false; інакше покласти
//       value в items[top], збільшити top, повернути true.
// pop:  якщо порожній - None; інакше зменшити top і повернути Some(items[top]).
// reverse_route: поклади всі точки route у стек, потім знімай їх в out.
//                Поверни кількість записаних в out точок (0, якщо не влазить у стек або в out).
const STACK_CAP: usize = 16;

struct IntStack {
    items: [i32; STACK_CAP],
    top: usize,
}

impl IntStack {
    fn new() -> Self {
        IntStack {
            items: [0; STACK_CAP],
            top: 0,
        }
    }

    fn push(&mut self, value: i32) -> bool {
        if self.top == STACK_CAP {
            return false;
        }
        self.items[self.top] = value;
        self.top += 1;
        true
    }

    fn pop(&mut self) -> Option<i32> {
        if self.top == 0 {
            return None;
        }
        self.top -= 1;
        Some(self.items[self.top])
    }
}

fn reverse_route(route: &[i32], out: &mut [i32]) -> usize {
    if route.len() > STACK_CAP || route.len() > out.len() {
        return 0;
    }
    let mut s = IntStack::new();
    for &p in route {
        s.push(p);
    }
    let mut n = 0;
    while let Some(p) = s.pop() {
        out[n] = p;
        n += 1;
    }
    n
}

// ---------------------------------------------------------------------------
// Вправа 2 (★★). Перевірка дужок у конфігураційному рядку: (), [], {}.
// Кожна відкрита дужка має бути закрита дужкою ТОГО Ж типу в правильному порядку.
// Інші символи ігноруй. "{a:[1,2]}" -> true, "([)]" -> false, "((" -> false, "" -> true.
// Використай локальний масив let mut stack = [0u8; 64] і лічильник; глибше 64 рівнів - false.
// Підказка: for c in text.bytes(), match c { b'(' | b'[' | b'{' => ..., b')' => ..., _ => {} }.
fn brackets_balanced(text: &str) -> bool {
    let mut stack = [0u8; 64];
    let mut top = 0;
    for c in text.bytes() {
        match c {
            b'(' | b'[' | b'{' => {
                if top == stack.len() {
                    return false;
                }
                stack[top] = c;
                top += 1;
            }
            b')' | b']' | b'}' => {
                let open = match c {
                    b')' => b'(',
                    b']' => b'[',
                    _ => b'{',
                };
                if top == 0 || stack[top - 1] != open {
                    return false;
                }
                top -= 1;
            }
            _ => {}
        }
    }
    top == 0
}

// ---------------------------------------------------------------------------
// Вправа 3 (★★). Один такт планувальника. Черга вже написана (TaskQueue).
// У черзі - тривалості задач (мс). Виконуй задачі З ПОЧАТКУ черги, поки наступна
// вміщується в залишок budget_ms. Виконану задачу знімай з черги. Щойно задача не влазить -
// зупиняйся (порядок порушувати не можна!). Поверни кількість виконаних задач.
// Підказка: peek дозволяє подивитись першу задачу, не знімаючи її; while let Some(ms) = ...
const TASK_CAP: usize = 8;

struct TaskQueue {
    items: [u32; TASK_CAP],
    head: usize,
    count: usize,
}

impl TaskQueue {
    fn new() -> Self {
        TaskQueue {
            items: [0; TASK_CAP],
            head: 0,
            count: 0,
        }
    }

    fn push(&mut self, ms: u32) -> bool {
        if self.count == TASK_CAP {
            return false;
        }
        self.items[(self.head + self.count) % TASK_CAP] = ms;
        self.count += 1;
        true
    }

    fn peek(&self) -> Option<u32> {
        if self.count == 0 {
            None
        } else {
            Some(self.items[self.head])
        }
    }

    fn pop(&mut self) -> Option<u32> {
        let ms = self.peek()?;
        self.head = (self.head + 1) % TASK_CAP;
        self.count -= 1;
        Some(ms)
    }
}

fn process_tick(tasks: &mut TaskQueue, budget_ms: u32) -> usize {
    let mut left = budget_ms;
    let mut done = 0;
    while let Some(ms) = tasks.peek() {
        if ms > left {
            break;
        }
        tasks.pop();
        left -= ms;
        done += 1;
    }
    done
}

// ---------------------------------------------------------------------------
// Вправа 4 (★★★). Кільцевий буфер історії висоти із ЗАТИРАННЯМ.
// push: записати в data[head], зсунути head по колу, збільшити count (не більше HIST_CAP).
// at(i): i = 0 - найстаріший. Найстаріший лежить в (head + HIST_CAP - count) % HIST_CAP.
// (Чому не (head - count) % HIST_CAP? Спробуй - і прочитай повідомлення паніки.)
const HIST_CAP: usize = 5;

struct AltHistory {
    data: [i32; HIST_CAP],
    head: usize,
    count: usize,
}

impl AltHistory {
    fn new() -> Self {
        AltHistory {
            data: [0; HIST_CAP],
            head: 0,
            count: 0,
        }
    }

    fn push(&mut self, value: i32) {
        self.data[self.head] = value;
        self.head = (self.head + 1) % HIST_CAP;
        if self.count < HIST_CAP {
            self.count += 1;
        }
    }

    fn at(&self, i: usize) -> i32 {
        let oldest = (self.head + HIST_CAP - self.count) % HIST_CAP;
        self.data[(oldest + i) % HIST_CAP]
    }
}

// ---------------------------------------------------------------------------
// Вправа 5 (★). Максимальна висота в історії (використай count і at).
// Для порожньої історії повертай 0.
fn max_in_history(h: &AltHistory) -> i32 {
    (0..h.count).map(|i| h.at(i)).max().unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Вправа 6 (★★★). Буфер прийому UART: черга байтів на 8 місць БЕЗ затирання.
// push: якщо повна - повернути false і НЕ змінювати дані; інакше записати в хвіст.
// pop: якщо порожня - None; інакше віддати найстаріший байт.
// Хвіст (куди писати) = (head + count) % UART_RX_CAP.
const UART_RX_CAP: usize = 8;

struct UartRx {
    data: [u8; UART_RX_CAP],
    head: usize,
    count: usize,
}

impl UartRx {
    fn new() -> Self {
        UartRx {
            data: [0; UART_RX_CAP],
            head: 0,
            count: 0,
        }
    }

    fn push(&mut self, byte: u8) -> bool {
        if self.count == UART_RX_CAP {
            return false;
        }
        self.data[(self.head + self.count) % UART_RX_CAP] = byte;
        self.count += 1;
        true
    }

    fn pop(&mut self) -> Option<u8> {
        if self.count == 0 {
            return None;
        }
        let b = self.data[self.head];
        self.head = (self.head + 1) % UART_RX_CAP;
        self.count -= 1;
        Some(b)
    }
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

    let mut s = IntStack::new();
    check(s.pop().is_none(), "1: з порожнього стека нічого не зняти");
    check(s.push(7) && s.push(8) && s.top == 2, "1: push двох елементів");
    check(
        s.pop() == Some(8) && s.pop() == Some(7),
        "1: pop у зворотному порядку",
    );
    let all = (0..STACK_CAP as i32).all(|i| s.push(i));
    check(
        all && !s.push(99) && s.top == STACK_CAP,
        "1: переповнення -> false",
    );
    let mut back = [0; 4];
    check(
        reverse_route(&[0, 1, 2, 3], &mut back) == 4 && back == [3, 2, 1, 0],
        "1: маршрут навпаки 3 2 1 0",
    );
    check(reverse_route(&[], &mut back) == 0, "1: порожній маршрут -> 0");
    check(
        reverse_route(&[1, 2, 3, 4, 5], &mut back) == 0,
        "1: out замалий -> 0",
    );

    check(
        brackets_balanced("{a:[1,2],b:(3)}"),
        "2: правильні вкладені дужки",
    );
    check(brackets_balanced(""), "2: порожній рядок - правильно");
    check(!brackets_balanced("([)]"), "2: перехрещені дужки");
    check(!brackets_balanced("(("), "2: незакриті");
    check(!brackets_balanced("())"), "2: зайва закрита");
    check(
        !brackets_balanced(&"(".repeat(65)),
        "2: глибше 64 рівнів -> false",
    );

    let mut tasks = TaskQueue::new();
    for ms in [3, 4, 5, 1] {
        tasks.push(ms);
    }
    check(
        process_tick(&mut tasks, 10) == 2,
        "3: 3 + 4 влазять у 10 мс, 5 - ні",
    );
    check(
        tasks.count == 2 && tasks.peek() == Some(5),
        "3: у черзі лишились 5 і 1, порядок той самий",
    );
    check(
        process_tick(&mut tasks, 6) == 2 && tasks.count == 0,
        "3: 5 + 1 = 6 - рівно в бюджет",
    );
    check(process_tick(&mut tasks, 6) == 0, "3: порожня черга -> 0");

    let mut h = AltHistory::new();
    h.push(1);
    h.push(2);
    check(
        h.count == 2 && h.at(0) == 1 && h.at(1) == 2,
        "4: два записи, ще не повний",
    );
    for i in 3..=7 {
        h.push(i);
    }
    check(h.count == HIST_CAP, "4: розмір не перевищує HIST_CAP");
    check(h.at(0) == 3 && h.at(4) == 7, "4: найстаріші (1, 2) затерто: 3..7");

    let mut alt = AltHistory::new();
    check(max_in_history(&alt) == 0, "5: порожня історія -> 0");
    for a in [-5, 40, 120, 80, 60, 30, 20] {
        alt.push(a);
    }
    check(max_in_history(&alt) == 120, "5: максимум серед 5 останніх = 120");
    alt.push(10);
    check(max_in_history(&alt) == 80, "5: 120 витіснено -> 80");
    let mut neg = AltHistory::new();
    neg.push(-7);
    neg.push(-3);
    check(
        max_in_history(&neg) == -3,
        "5: від'ємні висоти (нижче точки зльоту)",
    );

    let mut q = UartRx::new();
    check(q.pop().is_none(), "6: з порожньої черги нічого не дістати");
    let pushed = (0..8u8).all(|i| q.push(0xA0 + i));
    check(pushed && q.count == 8, "6: 8 байтів поміщаються");
    check(!q.push(0xFF) && q.count == 8, "6: дев'ятий байт відкинуто");
    check(q.pop() == Some(0xA0), "6: першим виходить перший");
    check(q.push(0xB0), "6: після pop є місце");
    let mut last = 0;
    while let Some(b) = q.pop() {
        last = b;
    }
    check(
        last == 0xB0 && q.count == 0,
        "6: останнім виходить останній (перехід через край)",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

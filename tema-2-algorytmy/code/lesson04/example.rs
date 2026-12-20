// Урок 4. Стек, черга, кільцевий буфер.
// Збірка: rustc --edition 2024 example.rs && ./example

// ---------- Стек на масиві: top - кількість елементів і місце наступного ----------
struct Stack<T, const N: usize> {
    items: [T; N],
    top: usize, // 0 - порожній
}

impl<T: Copy + Default, const N: usize> Stack<T, N> {
    fn new() -> Self {
        Stack {
            items: [T::default(); N],
            top: 0,
        }
    }

    fn push(&mut self, value: T) -> bool {
        if self.top == N {
            return false; // переповнення - кажемо про це, а не пишемо за межі
        }
        self.items[self.top] = value;
        self.top += 1;
        true
    }

    // Знімає верхній елемент. None - якщо стек порожній.
    fn pop(&mut self) -> Option<T> {
        if self.top == 0 {
            return None;
        }
        self.top -= 1;
        Some(self.items[self.top])
    }

    fn peek(&self) -> Option<T> {
        if self.top == 0 {
            None
        } else {
            Some(self.items[self.top - 1])
        }
    }
}

// ---------- Черга на масиві: head - звідки читати, count - скільки є ----------
struct Queue<T, const N: usize> {
    items: [T; N],
    head: usize,
    count: usize,
}

impl<T: Copy + Default, const N: usize> Queue<T, N> {
    fn new() -> Self {
        Queue {
            items: [T::default(); N],
            head: 0,
            count: 0,
        }
    }

    fn push(&mut self, value: T) -> bool {
        if self.count == N {
            return false; // повна - нове значення відкидаємо
        }
        let tail = (self.head + self.count) % N; // перше вільне місце
        self.items[tail] = value;
        self.count += 1;
        true
    }

    fn pop(&mut self) -> Option<T> {
        if self.count == 0 {
            return None;
        }
        let value = self.items[self.head];
        self.head = (self.head + 1) % N;
        self.count -= 1;
        Some(value)
    }
}

// ---------- Кільцевий буфер із затиранням: історія висоти ----------
const HIST_CAP: usize = 4;

struct AltHistory {
    data: [i32; HIST_CAP],
    head: usize,  // куди запишемо наступне значення
    count: usize, // скільки записів зараз є (не більше HIST_CAP)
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
        self.data[self.head] = value; // пишемо туди, куди вказує head
        self.head = (self.head + 1) % HIST_CAP; // зсуваємо head по колу
        if self.count < HIST_CAP {
            self.count += 1; // поки не заповнили - розмір росте
        }
    }

    // i = 0 - найстаріший запис, i = count - 1 - найновіший
    fn at(&self, i: usize) -> i32 {
        let oldest = (self.head + HIST_CAP - self.count) % HIST_CAP;
        self.data[(oldest + i) % HIST_CAP]
    }

    fn latest(&self) -> i32 {
        self.data[(self.head + HIST_CAP - 1) % HIST_CAP]
    }

    fn print(&self) {
        print!("[");
        for i in 0..self.count {
            print!("{}{}", if i > 0 { " " } else { "" }, self.at(i));
        }
        println!(
            "] count={}{}",
            self.count,
            if self.count == HIST_CAP {
                " (повний)"
            } else {
                ""
            }
        );
    }
}

// ---------- Буфер прийому UART: байти, БЕЗ затирання ----------
const UART_RX_CAP: usize = 8;

struct UartRx {
    bytes: Queue<u8, UART_RX_CAP>,
    dropped: u32, // скільки байтів загублено через переповнення
}

impl UartRx {
    fn push(&mut self, byte: u8) -> bool {
        let ok = self.bytes.push(byte);
        if !ok {
            self.dropped += 1;
        }
        ok
    }
}

fn main() {
    println!("=== Стек: шлях назад (останній прийшов - перший вийшов) ===");
    let mut crumbs: Stack<&str, 8> = Stack::new();
    for wp in ["HOME", "WP1", "WP2", "WP3"] {
        crumbs.push(wp);
    }
    println!(
        "На вершині: {}, усього: {}",
        crumbs.peek().unwrap_or("-"),
        crumbs.top
    );
    print!("Повертаємось:");
    while let Some(name) = crumbs.pop() {
        print!(" {name}");
    }
    println!();

    println!("\n=== Черга: команди (перший прийшов - перший вийшов) ===");
    let mut commands: Queue<&str, 4> = Queue::new();
    for cmd in ["ARM", "TAKEOFF 20", "GOTO WP1", "LAND"] {
        commands.push(cmd);
    }
    println!(
        "П'ята команда влізла? {}",
        if commands.push("RTL") {
            "так"
        } else {
            "ні, черга повна"
        }
    );
    let mut tick = 1;
    while let Some(cmd) = commands.pop() {
        println!("  такт {tick}: виконую {cmd}");
        tick += 1;
    }

    println!("\n=== Кільцевий буфер: історія висоти, {HIST_CAP} останні записи ===");
    let mut history = AltHistory::new();
    for alt in [10, 20, 30, 40, 50, 60] {
        history.push(alt);
        print!("push {alt} -> ");
        history.print();
    }
    println!("Найстаріший: {}, найновіший: {}", history.at(0), history.latest());
    println!("Сирий масив data: {:?}, head={}", history.data, history.head);
    println!("Пам'ять структури: {} байт (не росте!)", size_of::<AltHistory>());

    println!("\n=== Буфер UART на {UART_RX_CAP} байтів без затирання ===");
    let mut rx = UartRx {
        bytes: Queue::new(),
        dropped: 0,
    };
    let incoming = "ALT=120;BAT=87";
    for b in incoming.bytes() {
        rx.push(b);
    }
    println!(
        "Прийшло {} байтів, у буфері {}, загублено {}",
        incoming.len(),
        rx.bytes.count,
        rx.dropped
    );
    print!("Читаємо: ");
    while let Some(b) = rx.bytes.pop() {
        print!("{}", b as char);
    }
    println!();
}

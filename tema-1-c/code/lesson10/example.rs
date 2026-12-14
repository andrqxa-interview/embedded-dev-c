// Урок 10. Володіння, позичання, стек і купа, Box, Drop.
// Збірка: rustc --edition 2024 example.rs && ./example

// Тип з "деструктором": Drop викликається автоматично, коли значення зникає
struct ArmGuard {
    name: &'static str,
}

impl Drop for ArmGuard {
    fn drop(&mut self) {
        println!("  drop: {} - мотори роззброєно", self.name);
    }
}

fn print_log(log: &[u16]) {
    // лише позичає: читає, але не забирає
    println!("  у журналі {} записів", log.len());
}

fn consume_log(log: Vec<u16>) -> usize {
    // забирає володіння: після виклику log у викликача більше немає
    log.len()
} // тут log звільняється

fn add_reading(log: &mut Vec<u16>, rpm: u16) {
    log.push(rpm); // змінює чуже, але не забирає
}

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    // результат живе не довше за обидва аргументи
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("=== Copy: числа копіюються ===");
    let a = 120;
    let b = a; // копія
    println!("a = {a}, b = {b}");

    println!("=== Move: String переміщується ===");
    let s1 = String::from("SKY-1");
    let s2 = s1; // володіння перейшло до s2, s1 більше недійсна
    // println!("{s1}");    // ПОМИЛКА: borrow of moved value: `s1`
    let s3 = s2.clone(); // явна копія даних у купі
    println!("s2 = {s2}, s3 = {s3}");

    println!("=== Позичання ===");
    let mut log: Vec<u16> = Vec::new();
    add_reading(&mut log, 5200);
    add_reading(&mut log, 5150);
    print_log(&log);
    print_log(&log); // можна позичати скільки завгодно разів
    let n = consume_log(log); // а тут віддаємо назавжди
    println!("  consume_log повернув {n}");
    // print_log(&log);  // ПОМИЛКА: borrow of moved value: `log`

    println!("=== Час життя посилань ===");
    let first = String::from("LOITER");
    let result;
    {
        let second = String::from("RTL");
        result = longest(&first, &second);
        println!("  довший: {result}");
    } // second зникає тут - використовувати result далі вже не можна

    println!("=== Стек і купа ===");
    let on_stack = 42u32;
    let on_heap = Box::new(42u32); // значення в купі, Box - вказівник на нього
    println!("  стек: {:p}", &on_stack);
    println!("  купа: {:p}", on_heap);
    println!("  розмір Box<u32> = {} байт (лише адреса)", size_of::<Box<u32>>());

    println!("=== Vec росте: місткість ===");
    let mut v: Vec<u32> = Vec::new();
    let mut last_cap = v.capacity();
    for i in 0..20 {
        v.push(i);
        if v.capacity() != last_cap {
            println!("  len={:2} -> capacity {}", v.len(), v.capacity());
            last_cap = v.capacity();
        }
    }
    let fixed: Vec<u32> = Vec::with_capacity(64); // одне виділення наперед
    println!("  with_capacity(64): len={}, capacity={}", fixed.len(), fixed.capacity());

    println!("=== Drop: прибирання автоматичне ===");
    {
        let _outer = ArmGuard { name: "зовнішній" };
        let _inner = ArmGuard { name: "внутрішній" };
        println!("  кінець блоку");
    } // знищуються у зворотному порядку створення
    let guard = ArmGuard { name: "явний" };
    drop(guard); // знищити раніше кінця блоку
    println!("кінець main");
}

//! Урок 9. Найпростіший "фреймворк" модульних тестів своїми руками: макрос check! з файлом і рядком.
//! Тестуємо кільцевий буфер з src/ring_buffer.rs.
//! Запуск: cargo run --example own_check
use lesson09::ring_buffer::{CAPACITY, RingBuffer};

// Макрос, а не функція: тільки так можна підставити file!(), line!() і текст самої умови (stringify!).
macro_rules! check {
    ($stats:expr, $cond:expr) => {{
        $stats.0 += 1;
        if !$cond {
            println!("{}:{}: ПРОВАЛ: {}", file!(), line!(), stringify!($cond));
            $stats.1 += 1;
        }
    }};
}

fn main() {
    let mut stats = (0, 0); // (перевірок, провалено)

    let rb = RingBuffer::new();
    check!(stats, rb.is_empty());
    check!(stats, !rb.is_full());

    let mut rb = RingBuffer::new();
    rb.push(0xAA);
    rb.push(0x55);
    check!(stats, rb.pop() == Some(0xAA));
    check!(stats, rb.pop() == Some(0x55));

    let mut rb = RingBuffer::new();
    for i in 0..CAPACITY as u8 {
        rb.push(i);
    }
    check!(stats, rb.is_full());
    check!(stats, !rb.push(0xFF));
    check!(stats, rb.len() == 9); // навмисна помилка в ТЕСТІ: місткість 8, а не 9

    println!("Перевірок: {}, провалено: {}", stats.0, stats.1);
    std::process::exit(if stats.1 == 0 { 0 } else { 1 });
}

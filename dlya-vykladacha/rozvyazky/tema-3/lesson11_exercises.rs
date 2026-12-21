// Тема 3, урок 11. Розв'язки вправ: бюджет RAM, глибина стека, буфер без купи, пул блоків, звіт size.
// Збірка: rustc --edition 2024 lesson11_exercises.rs && ./lesson11_exercises

use std::fmt::{self, Write};

const F446_RAM: i64 = 128 * 1024;

// Вправа 1 (★): скільки байтів займе масив з count елементів типу T. Підказка: std::mem::size_of::<T>().
// (Компілятор може додати вирівнювання: додай у TelemetryPacket поле u16 - розмір стане 32, а не 30.)
#[derive(Clone, Copy)]
#[allow(dead_code)]
struct TelemetryPacket {
    time_ms: u32,
    lat_e7: i32,
    lon_e7: i32,
    alt_cm: i32,
    speed: [i16; 3],
    attitude: [i16; 3],
}

fn buffer_bytes<T>(count: usize) -> usize {
    count * std::mem::size_of::<T>()
}

// Вправа 2 (★★): бюджет RAM. total_ram - уся RAM, reserved_stack - скільки лишаємо під стек,
// alloc - розміри всіх статичних буферів. Поверни, скільки байтів залишиться
// (може бути від'ємним - тоді прошивка не влізе).
fn ram_left(total_ram: i64, reserved_stack: i64, alloc: &[i64]) -> i64 {
    total_ram - reserved_stack - alloc.iter().sum::<i64>()
}

// Вправа 3 (★★): на яку глибину можна рекурсивно викликати функцію, якщо кожен виклик з'їдає
// frame_bytes стека, а reserve_bytes треба лишити для переривань і решти програми.
// Глибина = (stack_bytes - reserve_bytes) / frame_bytes; якщо frame == 0 або запас >= стека - 0.
fn max_recursion_depth(stack_bytes: u32, frame_bytes: u32, reserve_bytes: u32) -> u32 {
    if frame_bytes == 0 {
        return 0;
    }
    stack_bytes.saturating_sub(reserve_bytes) / frame_bytes
}

// Вправа 4 (★★): сформувати рядок "ALT,<висота з 1 знаком>,BAT,<мілівольти>" у буфер buf БЕЗ купи
// (String в прошивці без alloc немає). Допиши write_str для SliceWriter: копіює, скільки влазить,
// і повертає Err(fmt::Error), якщо щось не вмістилося. Тоді write!(w, ...) теж поверне Err.
// format_telemetry повертає (скільки байтів записано, чи вмістився рядок повністю).
struct SliceWriter<'a> {
    buf: &'a mut [u8],
    len: usize,
}

impl Write for SliceWriter<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let free = self.buf.len() - self.len;
        let n = s.len().min(free);
        self.buf[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n;
        if n == s.len() { Ok(()) } else { Err(fmt::Error) }
    }
}

fn format_telemetry(buf: &mut [u8], alt_m: f64, bat_mv: i32) -> (usize, bool) {
    let mut w = SliceWriter { buf, len: 0 };
    let fit = write!(w, "ALT,{alt_m:.1},BAT,{bat_mv}").is_ok();
    (w.len, fit)
}

// Вправа 5 (★★★): пул блоків фіксованого розміру - заміна виділенню пам'яті в embedded.
// Пам'ять виділена заздалегідь (масив used), фрагментації немає: усі блоки однакові.
// alloc - знайти перший вільний блок, позначити зайнятим, повернути номер; немає - None.
// release(i) - звільнити блок i; false, якщо i поза межами або блок і так вільний (подвійне звільнення!).
// free_count - кількість вільних блоків.
const POOL_BLOCKS: usize = 4;

#[derive(Default)]
struct BlockPool {
    used: [bool; POOL_BLOCKS],
}

impl BlockPool {
    fn alloc(&mut self) -> Option<usize> {
        let i = self.used.iter().position(|&u| !u)?;
        self.used[i] = true;
        Some(i)
    }

    fn release(&mut self, index: usize) -> bool {
        match self.used.get_mut(index) {
            Some(u @ true) => {
                *u = false;
                true
            }
            _ => false,
        }
    }

    fn free_count(&self) -> usize {
        self.used.iter().filter(|&&u| !u).count()
    }
}

// Вправа 6 (★★): розібрати рядок звіту llvm-size (або arm-none-eabi-size), наприклад
//   "  11860      88    3196   15144    3b28 lesson11_memory"   (text data bss dec hex ім'я)
// і порахувати: Flash = text + data (початкові значення .data теж лежать у Flash),
// RAM = data + bss (статично, без стека й купи). None, якщо не вдалося прочитати три числа.
// Підказка: split_whitespace() і parse::<u32>().
fn parse_size_line(line: &str) -> Option<(u32, u32)> {
    let mut it = line.split_whitespace().map(str::parse::<u32>);
    let (text, data, bss) = (it.next()?.ok()?, it.next()?.ok()?, it.next()?.ok()?);
    Some((text + data, data + bss))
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
        buffer_bytes::<TelemetryPacket>(100) == 2800,
        "1: 100 пакетів телеметрії по 28 байтів = 2800 байтів",
    );
    check(buffer_bytes::<TelemetryPacket>(0) == 0, "1: 0 елементів");
    check(buffer_bytes::<u32>(256) == 1024, "1: 256 u32 = 1 КБ");

    check(
        ram_left(F446_RAM, 8192, &[2800, 1024, 512]) == 118_544,
        "2: F446 - місця досить",
    );
    check(
        ram_left(2048, 512, &[1024, 600]) == -88,
        "2: Arduino Uno - не влазить (від'ємне)",
    );
    check(ram_left(1000, 100, &[]) == 900, "2: без буферів");

    check(
        max_recursion_depth(4096, 100, 1024) == 30,
        "3: 4 КБ стеку, кадр 100 байтів",
    );
    check(
        max_recursion_depth(1024, 100, 2048) == 0,
        "3: запас більший за стек -> 0",
    );
    check(max_recursion_depth(1024, 0, 0) == 0, "3: кадр 0 -> 0");

    let mut buf = [0u8; 32];
    let (n, fit) = format_telemetry(&mut buf, 123.46, 11850);
    check(fit && &buf[..n] == b"ALT,123.5,BAT,11850", "4: рядок вмістився");
    let mut small = [0u8; 9];
    let (n, fit) = format_telemetry(&mut small, 123.46, 11850);
    check(!fit, "4: маленький буфер -> false");
    check(
        &small[..n] == b"ALT,123.5",
        "4: обрізали, але не вийшли за межі (9 байтів)",
    );

    let mut pool = BlockPool::default();
    check(pool.free_count() == 4, "5: спочатку 4 вільні");
    let a = pool.alloc();
    let b = pool.alloc();
    check(
        a == Some(0) && b == Some(1) && pool.free_count() == 2,
        "5: видали блоки 0 і 1",
    );
    check(pool.release(0) && pool.free_count() == 3, "5: звільнили 0");
    check(!pool.release(0), "5: подвійне звільнення -> false");
    check(pool.alloc() == Some(0), "5: звільнений блок використовується знову");
    pool.alloc();
    pool.alloc();
    check(
        pool.alloc().is_none() && pool.free_count() == 0,
        "5: пул вичерпано -> None",
    );
    check(!pool.release(7), "5: номер поза межами -> false");

    check(
        parse_size_line("  11860      88    3196   15144    3b28 lesson11_memory") == Some((11948, 3284)),
        "6: Flash = 11948, RAM = 3284",
    );
    check(
        parse_size_line("22692 116 18808 41616 a290 lesson12.elf").is_some_and(|(_, ram)| ram == 18924),
        "6: великий статичний буфер теж сидить у .bss",
    );
    check(
        parse_size_line("   text    data     bss     dec     hex filename").is_none(),
        "6: рядок заголовка -> None",
    );

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

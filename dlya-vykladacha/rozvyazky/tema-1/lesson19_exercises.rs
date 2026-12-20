// Урок 19. Розв'язки вправ: unsafe, сирі вказівники, volatile, FFI, макроси.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises

use std::ffi::{CStr, c_char};
use std::ptr;

// Вправа 1 (★): сума елементів через сирий вказівник (як дані з DMA-буфера, що прийшли з C).
// Підказка: unsafe { *ptr.add(i) }. Для len == 0 ptr може бути будь-яким - не розіменовуй його.
/// # Safety
/// ptr має вказувати на len послідовних ініціалізованих u16.
unsafe fn sum_raw(ptr: *const u16, len: usize) -> u32 {
    let mut sum = 0;
    for i in 0..len {
        // SAFETY: викликач гарантує len ініціалізованих u16 за ptr, тож i < len - в межах.
        sum += unsafe { *ptr.add(i) } as u32;
    }
    sum
}

// Вправа 2 (★★): робота з регістром периферії. Усі читання і записи - через
// ptr::read_volatile / ptr::write_volatile (компілятор не має права їх викинути чи об'єднати).
// set_bits: reg |= mask; clear_bits: reg &= !mask;
// read_field: width бітів, починаючи з shift; write_field: записати value у це поле, інші біти не чіпати.
// Приклад: поле MODER5 займає біти 10..=11: read_field(reg, 10, 2).
// Маска з width одиниць; width == 32 - усі біти (1 << 32 переповнило б u32).
fn field_mask(width: u32) -> u32 {
    if width >= 32 { u32::MAX } else { (1 << width) - 1 }
}

fn set_bits(reg: &mut u32, mask: u32) {
    let reg: *mut u32 = reg;
    // SAFETY: reg походить з &mut u32 - вирівняний, ініціалізований, ексклюзивний.
    unsafe { ptr::write_volatile(reg, ptr::read_volatile(reg) | mask) }
}

fn clear_bits(reg: &mut u32, mask: u32) {
    let reg: *mut u32 = reg;
    // SAFETY: як у set_bits.
    unsafe { ptr::write_volatile(reg, ptr::read_volatile(reg) & !mask) }
}

fn read_field(reg: &u32, shift: u32, width: u32) -> u32 {
    // SAFETY: reg походить з &u32 - вирівняний і ініціалізований.
    let value = unsafe { ptr::read_volatile(reg) };
    (value >> shift) & field_mask(width)
}

fn write_field(reg: &mut u32, shift: u32, width: u32, value: u32) {
    let mask = field_mask(width) << shift;
    let reg: *mut u32 = reg;
    // SAFETY: як у set_bits.
    unsafe {
        let old = ptr::read_volatile(reg);
        ptr::write_volatile(reg, (old & !mask) | ((value << shift) & mask));
    }
}

// Вправа 3 (★★★): безпечна обгортка над unsafe. Повернути дві НЕЗАЛЕЖНІ змінні половини буфера:
// першу - buf.len() / 2 елементів, другу - решту. Без split_at_mut! Лише as_mut_ptr і
// std::slice::from_raw_parts_mut. Напиши коментар // SAFETY: чому це коректно.
fn halves_mut(buf: &mut [u8]) -> (&mut [u8], &mut [u8]) {
    let len = buf.len();
    let mid = len / 2;
    let p = buf.as_mut_ptr();
    // SAFETY: [0, mid) і [mid, len) не перетинаються і лежать у межах buf; buf позичено
    // ексклюзивно на час обох результатів, тож двох &mut на один байт не буде.
    unsafe {
        (
            std::slice::from_raw_parts_mut(p, mid),
            std::slice::from_raw_parts_mut(p.add(mid), len - mid),
        )
    }
}

// Вправа 4 (★★): FFI. Оголоси функції C labs і strlen у блоці unsafe extern "C" та напиши
// безпечні обгортки. c_strlen приймає &CStr - він гарантує нуль у кінці.
unsafe extern "C" {
    fn labs(x: i64) -> i64; // у Linux x86_64 C-тип long - 64 біти
    fn strlen(s: *const c_char) -> usize;
}
fn c_labs(x: i64) -> i64 {
    // SAFETY: labs не має передумов для будь-якого long (крім i64::MIN - UB у C, як і в оригіналі).
    unsafe { labs(x) }
}

fn c_strlen(s: &CStr) -> usize {
    // SAFETY: CStr гарантує нуль у кінці, тож strlen не вийде за межі.
    unsafe { strlen(s.as_ptr()) }
}

// Вправа 5 (★★): макрос clamp_all!(low, high; a, b, c) -> масив [a, b, c], кожне обмежене [low, high].
// clamp_all!(1000, 2000; 900, 1500, 2300) == [1000, 1500, 2000]
macro_rules! clamp_all {
    ($low:expr, $high:expr; $($x:expr),* $(,)?) => {
        // Без .clamp(): для нетипізованих літералів (0.0, 1.0) метод викликати не можна.
        [$({
            let (low, high, x) = ($low, $high, $x);
            if x < low { low } else if x > high { high } else { x }
        }),*]
    };
}

// Вправа 6 (★★★): макрос i2c_devices! { baro => 0x76, imu => 0x68 } -> масив [(&str, u8); N]
// з назвою (stringify!) і адресою: [("baro", 0x76), ("imu", 0x68)].
macro_rules! i2c_devices {
    ($($name:ident => $addr:expr),* $(,)?) => {
        [$((stringify!($name), $addr)),*]
    };
}

// Вправа 7 (★★): заголовок пакета з байтів БЕЗ unsafe (у C тут був би каст вказівника на struct).
// Формат (little-endian): [0..2] id: u16, [2] flags: u8, [3..7] timestamp: u32. Довжина < 7 - None.
#[derive(Debug, PartialEq)]
struct Header {
    id: u16,
    flags: u8,
    timestamp: u32,
}

fn parse_header(bytes: &[u8]) -> Option<Header> {
    Some(Header {
        id: u16::from_le_bytes(bytes.get(0..2)?.try_into().ok()?),
        flags: *bytes.get(2)?,
        timestamp: u32::from_le_bytes(bytes.get(3..7)?.try_into().ok()?),
    })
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

    let samples = [1000u16, 2000, 3000, 65535];
    check(unsafe { sum_raw(samples.as_ptr(), samples.len()) } == 71535, "sum_raw: 4 значення");
    check(unsafe { sum_raw(ptr::null(), 0) } == 0, "sum_raw(null, 0) == 0");

    let mut odr = 0b0001u32;
    set_bits(&mut odr, 1 << 5);
    check(odr == 0b10_0001, "set_bits: pin 5");
    clear_bits(&mut odr, 0b1);
    check(odr == 0b10_0000, "clear_bits: pin 0");
    let moder = 0b11_01_00_00_00_00u32; // MODER5 = 0b11, MODER4 = 0b01
    check(read_field(&moder, 10, 2) == 0b11 && read_field(&moder, 8, 2) == 0b01, "read_field: MODER5, MODER4");
    let mut m = 0xFFFF_FFFFu32;
    write_field(&mut m, 10, 2, 0b01);
    check(m == 0xFFFF_F7FF, "write_field: MODER5 = 01, решта не змінилась");

    let mut buf = [1u8, 2, 3, 4, 5];
    let (a, b) = halves_mut(&mut buf);
    check(a.len() == 2 && b.len() == 3, "halves_mut: 2 + 3");
    if let (Some(x), Some(y)) = (a.first_mut(), b.get_mut(2)) {
        *x = 10;
        *y = 50;
    }
    check(buf == [10, 2, 3, 4, 50], "halves_mut: обидві половини змінюються");
    let mut empty: [u8; 0] = [];
    let (x, y) = halves_mut(&mut empty);
    check(x.is_empty() && y.is_empty(), "halves_mut([]) - дві порожні");

    check(c_labs(-42) == 42 && c_labs(7) == 7, "c_labs через FFI");
    check(c_strlen(c"DRONE-7") == 7 && c_strlen(c"") == 0, "c_strlen через FFI");

    check(clamp_all!(1000, 2000; 900, 1500, 2300) == [1000, 1500, 2000], "clamp_all! для газу");
    check(clamp_all!(0.0, 1.0; -0.5, 0.25) == [0.0, 0.25], "clamp_all! для f64");

    let devs = i2c_devices! { baro => 0x76, imu => 0x68 };
    check(devs == [("baro", 0x76), ("imu", 0x68)], "i2c_devices!");

    let pkt = [0x34, 0x12, 0b101, 0x78, 0x56, 0x34, 0x12, 0xFF];
    check(parse_header(&pkt) == Some(Header { id: 0x1234, flags: 5, timestamp: 0x1234_5678 }), "parse_header");
    check(parse_header(&pkt[..6]).is_none(), "parse_header: закороткий - None");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}

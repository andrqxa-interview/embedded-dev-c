// Урок 19. unsafe, сирі вказівники, volatile, FFI, макроси.
// Збірка: rustc --edition 2024 example.rs && ./example

use std::ffi::{CStr, c_char};
use std::ptr;

// ---------- Імітація регістра периферії (на STM32 це була б адреса 0x4002_0014) ----------
const ODR_PIN5: u32 = 1 << 5;

fn gpio_set(reg: *mut u32, mask: u32) {
    // SAFETY: reg вказує на живе вирівняне u32 (перевіряє той, хто викликає, - див. main)
    unsafe {
        let v = ptr::read_volatile(reg);
        ptr::write_volatile(reg, v | mask);
    }
}

// ---------- Безпечна обгортка над unsafe ----------
/// Поділити буфер на дві частини, які можна змінювати одночасно.
fn split_mut(buf: &mut [u8], mid: usize) -> (&mut [u8], &mut [u8]) {
    assert!(mid <= buf.len()); // перевірка, на якій тримається безпечність
    let len = buf.len();
    let p = buf.as_mut_ptr();
    // SAFETY: [0, mid) і [mid, len) не перетинаються і лежать у межах buf
    unsafe { (std::slice::from_raw_parts_mut(p, mid), std::slice::from_raw_parts_mut(p.add(mid), len - mid)) }
}

// ---------- FFI: функції стандартної бібліотеки C ----------
unsafe extern "C" {
    fn abs(x: i32) -> i32;
    fn strlen(s: *const c_char) -> usize;
}

// Функція, яку можна викликати з C: extern "C" + незмінне ім'я в об'єктному файлі
#[unsafe(no_mangle)]
pub extern "C" fn drone_battery_percent(millivolts: u32) -> u8 {
    (millivolts.saturating_sub(14_000) * 100 / 2_800).min(100) as u8
}

// ---------- Макроси ----------
macro_rules! max_of {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let a = $x;
        let b = max_of!($($rest),+);
        if a > b { a } else { b }
    }};
}

macro_rules! registers {
    ($($name:ident = $addr:expr),* $(,)?) => {
        $(#[allow(dead_code)] const $name: u32 = $addr;)*
        const REGISTER_NAMES: &[(&str, u32)] = &[$((stringify!($name), $addr)),*];
    };
}

registers! {
    GPIOA_MODER = 0x4002_0000,
    GPIOA_ODR = 0x4002_0014,
}

fn main() {
    println!("=== Сирі вказівники ===");
    let alt: i32 = 120;
    let p: *const i32 = &alt; // створити сирий вказівник - безпечно
    let v = unsafe { *p }; // розіменувати - лише в unsafe
    println!("через вказівник: {v}, адреса {p:p}");

    println!("=== volatile-запис у \"регістр\" ===");
    let mut odr: u32 = 0;
    gpio_set(&mut odr, ODR_PIN5);
    println!("ODR = {odr:#010b} (pin 5 увімкнено)");

    println!("=== Безпечна обгортка ===");
    let mut buf = [1u8, 2, 3, 4, 5, 6];
    let (head, tail) = split_mut(&mut buf, 2);
    head[0] = 0xAA;
    tail[0] = 0xBB;
    println!("{buf:x?}");

    println!("=== FFI: виклик C ===");
    let name = c"DRONE-7"; // C-рядок з нулем у кінці
    unsafe {
        println!("abs(-42) = {}", abs(-42));
        println!("strlen(\"DRONE-7\") = {}", strlen(name.as_ptr()));
    }
    let back: &CStr = name;
    println!("назад у Rust: {:?}", back.to_str());
    println!("drone_battery_percent(15400) = {}", drone_battery_percent(15_400));

    println!("=== Макроси ===");
    println!("max_of!(3, 17, 9) = {}", max_of!(3, 17, 9));
    println!("max_of!(2.5) = {}", max_of!(2.5));
    for (name, addr) in REGISTER_NAMES {
        println!("{name} = {addr:#010x}");
    }
    println!("GPIOA_ODR як константа: {GPIOA_ODR:#x}");
}

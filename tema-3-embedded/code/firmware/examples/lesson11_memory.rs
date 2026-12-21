//! Урок 11. Де що лежить у пам'яті STM32F446RE (Flash 512 КБ @ 0x08000000, RAM 128 КБ @ 0x20000000).
//! Друкуємо адреси змінних різних видів, межі секцій з лінкер-скрипта cortex-m-rt, міряємо глибину
//! стека "фарбуванням" (фіча `paint-stack`) і пробуємо маленьку купу з `embedded-alloc`.
//!
//! Запуск: cargo run --release --example lesson11_memory
//! Розміри секцій: llvm-size target/thumbv7em-none-eabihf/release/examples/lesson11_memory
#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use core::cell::RefCell;
use core::hint::black_box;
use core::sync::atomic::{AtomicU32, Ordering};

use critical_section::Mutex;
use defmt::info;
use embedded_alloc::LlffHeap as Heap;
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

// Символи з лінкер-скрипта cortex-m-rt (link.x). Це не змінні, а лише АДРЕСИ.
unsafe extern "C" {
    static __sidata: u8; // звідки у Flash копіювати початкові значення .data
    static __sdata: u8; // початок .data у RAM
    static __edata: u8; // кінець .data
    static __sbss: u8; // початок .bss
    static __ebss: u8; // кінець .bss
    static _stack_end: u8; // нижня межа стека (одразу після .bss / купи)
    static _stack_start: u8; // вершина стека = кінець RAM (0x20020000)
}

const STACK_PAINT: u32 = 0xCCCC_CCCC; // cortex-m-rt::STACK_PAINT_VALUE

// Незмінний static - у Flash (.rodata) і не займає RAM
static SINE_TABLE: [u16; 8] = [0, 1253, 2317, 3027, 3276, 3027, 2317, 1253];
// Змінний static з ненульовим значенням - секція .data (значення копіюється з Flash у RAM при старті)
static BOOT_COUNT: AtomicU32 = AtomicU32::new(42);
// Змінний static з нулями - секція .bss (обнуляється при старті)
static LOG_BUFFER: Mutex<RefCell<[u8; 1024]>> = Mutex::new(RefCell::new([0; 1024]));

#[global_allocator]
static HEAP: Heap = Heap::empty(); // купа для `alloc`: Vec, Box, String

fn addr<T>(x: &T) -> u32 {
    x as *const T as u32
}

/// Найнижча адреса, до якої колись доходив стек: перше слово знизу, що вже не "фарба".
fn stack_used_max() -> u32 {
    let bottom = &raw const _stack_end as u32;
    let top = &raw const _stack_start as u32;
    let mut a = bottom;
    // SAFETY: читаємо слова RAM між межами стека, які дав лінкер
    while a < top && unsafe { core::ptr::read_volatile(a as *const u32) } == STACK_PAINT {
        a += 4;
    }
    top - a
}

/// Рекурсія з локальним масивом - щоб стек "поглибшав".
fn deep_function(depth: u32) -> u32 {
    let local = black_box([depth as u8; 64]); // black_box - щоб компілятор не викинув масив
    if depth == 0 {
        return u32::from(local[1]);
    }
    deep_function(depth - 1) + u32::from(local[0])
}

#[cortex_m_rt::entry]
fn main() -> ! {
    let _p = board::init(); // 84 МГц; ще й підключає таблицю векторів з embassy-stm32
    // SAFETY: викликаємо один раз, до першого виділення пам'яті; 1 КБ купи - статичний масив у .bss
    unsafe {
        embedded_alloc::init!(HEAP, 1024);
    }
    let local_var = black_box(7u32); // локальна - на стеку

    info!("Урок 11: пам'ять");
    info!("static таблиця     {=u32:#010x}  (Flash)", addr(&SINE_TABLE));
    info!(
        "deep_function (код) {=u32:#010x}  (Flash)",
        deep_function as *const () as u32
    );
    info!(
        ".data BOOT_COUNT   {=u32:#010x} = {}",
        addr(&BOOT_COUNT),
        BOOT_COUNT.load(Ordering::Relaxed)
    );
    info!(".bss  LOG_BUFFER   {=u32:#010x}", addr(&LOG_BUFFER));
    info!("стек  local_var    {=u32:#010x} = {}", addr(&local_var), local_var);
    let (sdata, edata) = (&raw const __sdata as u32, &raw const __edata as u32);
    let (sbss, ebss) = (&raw const __sbss as u32, &raw const __ebss as u32);
    info!(
        ".data {} байт, .bss {} байт, стек від {=u32:#010x} до {=u32:#010x}",
        edata - sdata,
        ebss - sbss,
        &raw const _stack_end as u32,
        &raw const _stack_start as u32
    );
    info!(
        "Початкові значення .data лежать у Flash за адресою {=u32:#010x}",
        &raw const __sidata as u32
    );

    // Купа: маленьке виділення вдається, завелике - повертає помилку, а не падає
    let mut small: Vec<u8> = Vec::new();
    let ok = small.try_reserve(512).is_ok();
    info!("Vec на 512 байт: {}, адреса {=u32:#010x}", ok, small.as_ptr() as u32);
    let mut huge: Vec<u8> = Vec::new();
    info!(
        "Vec на 200 КБ: {} (помилку треба обробити)",
        huge.try_reserve(200 * 1024).is_ok()
    );

    let r = deep_function(black_box(20)); // 21 виклик x (64 байти + службові)
    info!("Результат {}; максимальна глибина стека: {} байт", r, stack_used_max());

    critical_section::with(|cs| LOG_BUFFER.borrow_ref_mut(cs).fill(0));
    BOOT_COUNT.fetch_add(1, Ordering::Relaxed);
    loop {
        cortex_m::asm::wfi();
    }
}

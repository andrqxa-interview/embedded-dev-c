//! Урок 8. Ті самі LED і кнопка, але через регістри STM32F446, без драйвера GPIO embassy.
//! LD2 = PA5 (вихід), B1 = PC13 (вхід, натиснута = LOW).
//! Відпущена кнопка - LD2 блимає повільно (1 Гц), затиснута - швидко (5 Гц).
//! На старті міряємо лічильником тактів DWT, скільки коштує перемикання піна трьома способами.
//!
//! Два рівні доступу до регістрів:
//! * "сирі" адреси з Reference Manual і `read_volatile`/`write_volatile` - як `GPIOA->ODR` у C;
//! * PAC (`embassy_stm32::pac`) - згенеровані з опису чипа типи й імена: `pac::GPIOA.bsrr()`.
//!
//! Запуск: cargo run --release --example lesson08_registers
#![no_std]
#![no_main]

use core::ptr::{read_volatile, write_volatile};

use cortex_m::peripheral::DWT;
use defmt::info;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::pac;
use embassy_time::{Duration, Instant};
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

// Адреси з Reference Manual RM0390 (розділ "Memory map" і таблиці регістрів)
const RCC_AHB1ENR: *mut u32 = 0x4002_3830 as *mut u32; // RCC 0x4002_3800 + 0x30
const GPIOA_MODER: *mut u32 = 0x4002_0000 as *mut u32; // GPIOA + 0x00
const GPIOA_OTYPER: *mut u32 = 0x4002_0004 as *mut u32; // GPIOA + 0x04
const GPIOA_OSPEEDR: *mut u32 = 0x4002_0008 as *mut u32; // GPIOA + 0x08
const GPIOA_ODR: *mut u32 = 0x4002_0014 as *mut u32; // GPIOA + 0x14
const GPIOC_MODER: *mut u32 = 0x4002_0800 as *mut u32; // GPIOC + 0x00
const GPIOC_PUPDR: *mut u32 = 0x4002_080C as *mut u32; // GPIOC + 0x0C

const LED_BIT: usize = 5; // PA5
const BUTTON_BIT: usize = 13; // PC13

/// Читання-зміна-запис регістра за адресою, як `*reg = f(*reg)` у C.
///
/// # Safety
/// `reg` - адреса існуючого регістра, а зміна не ламає периферію, якою керує інший код.
unsafe fn modify(reg: *mut u32, f: impl FnOnce(u32) -> u32) {
    unsafe { write_volatile(reg, f(read_volatile(reg))) }
}

fn led_on() {
    pac::GPIOA.bsrr().write(|w| w.set_bs(LED_BIT, true)); // молодші 16 бітів BSRR: "встановити"
}

fn led_off() {
    pac::GPIOA.bsrr().write(|w| w.set_br(LED_BIT, true)); // старші 16 бітів BSRR: "скинути"
}

fn led_is_on() -> bool {
    pac::GPIOA.odr().read().odr(LED_BIT) == pac::gpio::vals::Odr::HIGH
}

fn button_pressed() -> bool {
    pac::GPIOC.idr().read().idr(BUTTON_BIT) == pac::gpio::vals::Idr::LOW // активний LOW
}

fn gpio_init_registers() {
    // SAFETY: адреси - з RM0390; PA5 і PC13 у цій програмі більше ніхто не використовує
    unsafe {
        // 1) Тактування портів A і C (embassy_stm32::init уже ввімкнув усі порти - повтор не шкодить)
        modify(RCC_AHB1ENR, |r| r | (1 << 0) | (1 << 2));
        let _ = read_volatile(RCC_AHB1ENR); // коротка пауза, поки такт дійде до порту

        // 2) PA5 - вихід: поле MODER5 (біти 11:10) = 01
        modify(GPIOA_MODER, |r| {
            (r & !(0b11 << (LED_BIT * 2))) | (0b01 << (LED_BIT * 2))
        });
        modify(GPIOA_OTYPER, |r| r & !(1 << LED_BIT)); // push-pull (0)
        modify(GPIOA_OSPEEDR, |r| r & !(0b11 << (LED_BIT * 2))); // низька швидкість фронтів (00)

        // 3) PC13 - вхід: MODER13 (біти 27:26) = 00, без внутрішньої підтяжки (на платі є зовнішня)
        modify(GPIOC_MODER, |r| r & !(0b11 << (BUTTON_BIT * 2)));
        modify(GPIOC_PUPDR, |r| r & !(0b11 << (BUTTON_BIT * 2)));
    }
}

fn benchmark(led: &mut Output<'_>) {
    const N: u32 = 1000;
    let start = DWT::cycle_count();
    for _ in 0..N {
        led.toggle();
    }
    let embassy_cycles = DWT::cycle_count().wrapping_sub(start);

    let start = DWT::cycle_count();
    for _ in 0..N {
        pac::GPIOA.odr().modify(|w| {
            let on = w.odr(LED_BIT) == pac::gpio::vals::Odr::HIGH;
            w.set_odr(
                LED_BIT,
                if on {
                    pac::gpio::vals::Odr::LOW
                } else {
                    pac::gpio::vals::Odr::HIGH
                },
            );
        });
    }
    let pac_cycles = DWT::cycle_count().wrapping_sub(start);

    let start = DWT::cycle_count();
    for _ in 0..N {
        // SAFETY: PA5 - наш; читання-зміна-запис ODR (не атомарно, див. урок)
        unsafe { modify(GPIOA_ODR, |r| r ^ (1 << LED_BIT)) };
    }
    let raw_cycles = DWT::cycle_count().wrapping_sub(start);
    info!(
        "1000 перемикань: Output::toggle = {} тактів, PAC odr = {} тактів, сирий ODR ^= = {} тактів",
        embassy_cycles, pac_cycles, raw_cycles
    );
}

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = board::init();
    // Лічильник тактів ядра DWT.CYCCNT (є в Cortex-M3/M4/M7)
    let mut cp = cortex_m::Peripherals::take().expect("core peripherals");
    cp.DCB.enable_trace();
    cp.DWT.enable_cycle_counter();

    info!("Урок 8: регістри");
    {
        let mut led = Output::new(p.PA5, Level::Low, Speed::Low);
        benchmark(&mut led);
    } // drop(led): embassy відключає пін (аналоговий режим), далі - наші регістри

    gpio_init_registers();
    // молодші 8 бітів AHB1ENR - тактування портів GPIOA..GPIOH (біт 0 = A, біт 2 = C)
    info!("RCC.AHB1ENR & 0xFF = {=u32:#04x}", pac::RCC.ahb1enr().read().0 & 0xFF);
    info!("GPIOA.MODER = {=u32:#010x}", pac::GPIOA.moder().read().0);
    info!("GPIOC.MODER = {=u32:#010x}", pac::GPIOC.moder().read().0);

    let mut last_toggle = Instant::now();
    let mut last_pressed = false;
    loop {
        let pressed = button_pressed();
        let half_period = Duration::from_millis(if pressed { 100 } else { 500 });
        if last_toggle.elapsed() >= half_period {
            last_toggle = Instant::now();
            if led_is_on() {
                led_off();
            } else {
                led_on();
            }
        }
        if pressed != last_pressed {
            last_pressed = pressed;
            let idr = pac::GPIOC.idr().read().0 & 0xFFFF;
            info!(
                "{}, GPIOC.IDR = {=u32:#06x}",
                if pressed {
                    "Натиснуто"
                } else {
                    "Відпущено"
                },
                idr
            );
        }
    }
}

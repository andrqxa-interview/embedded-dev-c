//! Урок 7. Переривання і неблокуючий код.
//! * Кнопка B1 (PC13) викликає переривання EXTI13 (спадний фронт: HIGH -> LOW);
//!   обробник embassy будить задачу `button`.
//! * Таймер TIM6 викликає НАШ обробник 10 разів на секунду - незалежно від того, чим зайнятий main.
//! * Головна задача одночасно блимає LD2 і раз на секунду друкує звіт. Жодної блокуючої затримки!
//!
//! Запуск: cargo run --release --example lesson07_interrupts
#![no_std]
#![no_main]

use core::cell::Cell;
use core::sync::atomic::{AtomicU32, Ordering};

use critical_section::Mutex;
use defmt::info;
use embassy_executor::Spawner;
use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::gpio::{Level, Output, Pull, Speed};
use embassy_stm32::interrupt;
use embassy_stm32::pac;
use embassy_time::{Duration, Instant, Ticker};
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

// Вектор EXTI15_10 (спільний для ліній 10..15) обслуговує обробник з embassy-stm32
embassy_stm32::bind_interrupts!(struct Irqs {
    EXTI15_10 => exti::InterruptHandler<interrupt::typelevel::EXTI15_10>;
});

const ISR_DEBOUNCE: Duration = Duration::from_millis(50); // ігноруємо фронти швидше за 50 мс

// Спільні з перериваннями дані: атомарний лічильник або Mutex з критичною секцією, а не static mut
static PRESS_COUNT: AtomicU32 = AtomicU32::new(0);
static TIM6_STATS: Mutex<Cell<(u32, u64)>> = Mutex::new(Cell::new((0, 0))); // (тіків, мс останнього)

/// Обробник переривання TIM6: ім'я = вектор з таблиці (`TIM6_DAC`). Коротко: скинути прапорець, порахувати.
#[interrupt]
fn TIM6_DAC() {
    pac::TIM6.sr().modify(|w| w.set_uif(false)); // без цього переривання повторюватиметься безкінечно
    let now_ms = Instant::now().as_millis();
    critical_section::with(|cs| {
        let (ticks, _) = TIM6_STATS.borrow(cs).get();
        TIM6_STATS.borrow(cs).set((ticks + 1, now_ms));
    });
}

/// 84 МГц / 8400 = 10 кГц; / 1000 = 10 Гц -> переривання кожні 100 мс.
fn timer6_init() {
    pac::RCC.apb1enr().modify(|w| w.set_tim6en(true)); // тактування TIM6
    let tim = pac::TIM6;
    tim.psc().write_value(8400 - 1);
    tim.arr().write(|w| w.set_arr(1000 - 1));
    tim.dier().modify(|w| w.set_uie(true)); // переривання на кожне переповнення
    tim.cr1().modify(|w| w.set_cen(true)); // старт
    let mut nvic = unsafe { cortex_m::Peripherals::steal() }.NVIC;
    // SAFETY: обробник TIM6_DAC вище не чіпає даних без критичної секції; пріоритет 6 << 4
    unsafe {
        nvic.set_priority(pac::Interrupt::TIM6_DAC, 6 << 4); // у F4 значущі лише 4 старші біти
        cortex_m::peripheral::NVIC::unmask(pac::Interrupt::TIM6_DAC);
    }
}

#[embassy_executor::task]
async fn button(mut btn: ExtiInput<'static, embassy_stm32::mode::Async>) {
    let mut last_press = Instant::from_ticks(0);
    loop {
        btn.wait_for_falling_edge().await; // задача спить, доки обробник EXTI її не розбудить
        let now = Instant::now();
        if now - last_press >= ISR_DEBOUNCE {
            last_press = now;
            let count = PRESS_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
            info!("Натискання #{} о {} мс", count, now.as_millis());
        }
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = board::init();
    let mut led = Output::new(p.PA5, Level::Low, Speed::Low);
    let btn = ExtiInput::new(p.PC13, p.EXTI13, Pull::None, Irqs); // на платі вже є підтяжка
    timer6_init();
    spawner.spawn(button(btn).expect("задача button"));

    info!("Урок 7: натискай B1, LD2 блимає без блокуючих затримок");
    let mut ticker = Ticker::every(Duration::from_millis(250)); // 2 Гц, без "дрейфу"
    let mut n: u32 = 0;
    loop {
        ticker.next().await;
        led.toggle();
        n += 1;
        if n.is_multiple_of(4) {
            // Критична секція: обидва числа - з одного й того самого переривання
            let (ticks, _last_ms) = critical_section::with(|cs| TIM6_STATS.borrow(cs).get());
            info!(
                "[звіт] час, с: {}, натискань: {}, тіків TIM6: {}",
                Instant::now().as_secs(),
                PRESS_COUNT.load(Ordering::Relaxed),
                ticks
            );
        }
    }
}

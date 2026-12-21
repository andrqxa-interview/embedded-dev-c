//! Урок 12. Задачі embassy на Nucleo-F446RE: два виконавці з різними пріоритетами, черга, м'ютекс.
//! * sensor    (виконавець у перериванні, вищий пріоритет) - кожні 20 мс міряє потенціометр A0 (PA0)
//!   і кладе відлік у чергу (Channel);
//! * telemetry - забирає відліки з черги, усереднює по 10 і друкує 5 разів на секунду;
//! * button    - спить, поки переривання EXTI не розбудить її натисканням B1, і друкує статистику;
//! * blink     - блимає LD2 (2 Гц).
//!
//! Запуск: cargo run --release --example lesson12_tasks
#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::{InterruptExecutor, Spawner};
use embassy_stm32::adc::{Adc, SampleTime};
use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::gpio::{Level, Output, Pull, Speed};
use embassy_stm32::interrupt;
use embassy_stm32::interrupt::{InterruptExt, Priority};
use embassy_stm32::mode::Async;
use embassy_stm32::peripherals::{ADC1, PA0};
use embassy_stm32::{Peri, bind_interrupts};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embassy_sync::mutex::Mutex;
use embassy_time::{Duration, Instant, Ticker, Timer, with_timeout};
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    EXTI15_10 => exti::InterruptHandler<interrupt::typelevel::EXTI15_10>;
});

#[derive(Clone, Copy)]
struct Sample {
    tick_ms: u64, // коли виміряно
    raw: u16,     // відлік АЦП 0..4095
}

#[derive(Default)]
struct Stats {
    printed: u32, // скільки рядків надрукувала telemetry
    dropped: u32, // скільки відліків не влізло в чергу
}

// Черга на 16 відліків. CriticalSectionRawMutex - бо пишуть і читають задачі на РІЗНИХ виконавцях
static SAMPLES: Channel<CriticalSectionRawMutex, Sample, 16> = Channel::new();
// Спільна статистика: пишуть sensor і telemetry, читає button
static STATS: Mutex<CriticalSectionRawMutex, Stats> = Mutex::new(Stats { printed: 0, dropped: 0 });

// Другий виконавець працює в обробнику "чужого" переривання UART4 (сам UART4 ми не використовуємо)
static EXECUTOR_HIGH: InterruptExecutor = InterruptExecutor::new();

#[interrupt]
unsafe fn UART4() {
    // SAFETY: викликаємо лише з обробника того переривання, яке передали в start()
    unsafe { EXECUTOR_HIGH.on_interrupt() }
}

#[embassy_executor::task]
async fn sensor(mut adc: Adc<'static, ADC1>, mut pin: Peri<'static, PA0>) {
    let mut ticker = Ticker::every(Duration::from_millis(20)); // рівно 50 Гц, без накопичення похибки
    loop {
        let raw = adc.blocking_read(&mut pin, SampleTime::CYCLES480);
        let s = Sample {
            tick_ms: Instant::now().as_millis(),
            raw,
        };
        if SAMPLES.try_send(s).is_err() {
            // черга повна: споживач не встигає - відлік втрачаємо (і це видно в логах)
            STATS.lock().await.dropped += 1;
            info!("[sensor] черга повна!");
        }
        ticker.next().await;
    }
}

#[embassy_executor::task]
async fn telemetry() {
    let (mut sum, mut n) = (0u32, 0u32);
    loop {
        // Чекаємо відлік до 100 мс; поки черга порожня - задача спить і не їсть процесор
        let Ok(s) = with_timeout(Duration::from_millis(100), SAMPLES.receive()).await else {
            info!("[telemetry] немає даних від датчика");
            continue;
        };
        sum += u32::from(s.raw);
        n += 1;
        if n == 10 {
            let avg = sum / n;
            info!(
                "[telemetry] t={} мс  POT={}  U={} мВ",
                s.tick_ms,
                avg,
                avg * 3300 / 4095
            );
            STATS.lock().await.printed += 1;
            (sum, n) = (0, 0);
        }
    }
}

#[embassy_executor::task]
async fn button(mut btn: ExtiInput<'static, Async>) {
    loop {
        btn.wait_for_falling_edge().await; // спить, поки переривання EXTI не розбудить
        let stats = STATS.lock().await;
        info!(
            "[button] B1! рядків телеметрії: {}, втрачено відліків: {}, у черзі зараз: {}",
            stats.printed,
            stats.dropped,
            SAMPLES.len()
        );
        drop(stats); // м'ютекс тримаємо якомога коротше
        Timer::after_millis(200).await; // грубе усунення дребезгу
    }
}

#[embassy_executor::task]
async fn blink(mut led: Output<'static>) {
    let mut ticker = Ticker::every(Duration::from_millis(250));
    loop {
        led.toggle();
        ticker.next().await;
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = board::init();
    info!("Урок 12: задачі embassy");

    // Виконавець з вищим пріоритетом: його задачі витісняють задачі main-виконавця
    interrupt::UART4.set_priority(Priority::P6);
    let high = EXECUTOR_HIGH.start(interrupt::UART4);
    high.spawn(sensor(Adc::new(p.ADC1), p.PA0).expect("задача sensor"));

    // Звичайний виконавець (thread mode, найнижчий пріоритет) - решта задач
    spawner.spawn(telemetry().expect("задача telemetry"));
    spawner.spawn(button(ExtiInput::new(p.PC13, p.EXTI13, Pull::None, Irqs)).expect("задача button"));
    spawner.spawn(blink(Output::new(p.PA5, Level::Low, Speed::Low)).expect("задача blink"));
}

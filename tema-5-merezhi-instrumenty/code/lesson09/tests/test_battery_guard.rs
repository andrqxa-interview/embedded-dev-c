#![allow(unused)] // константи й імпорти знадобляться, коли заміниш todo!()
//! Урок 9. Тести сторожа батареї без плати: напругу дає замикання (fake АЦП),
//! світлодіод - FakeLed, що реалізує трейт Led. Вправа 3: заміни todo!().
use std::cell::Cell;

use lesson09::battery_guard::{BatteryGuard, BatteryState, CONFIRM_SAMPLES};
use lesson09::hal::Led;

// Fake HAL: замість справжнього світлодіода просто запам'ятовуємо, що просили зробити.
#[derive(Default)]
struct FakeLed {
    on: bool,
    calls: u32,
}

impl Led for FakeLed {
    fn set(&mut self, on: bool) {
        self.on = on;
        self.calls += 1;
    }
}

// Fake АЦП: тест кладе напругу в Cell, сторож її "вимірює" через замикання.
fn guard(mv: &Cell<u16>, cells: u16) -> BatteryGuard<impl FnMut() -> u16 + '_, FakeLed> {
    BatteryGuard::new(|| mv.get(), cells, FakeLed::default())
}

// Готовий: повна батарея - Ok, світлодіод не чіпали.
#[test]
fn full_battery_is_ok() {
    let mv = Cell::new(12600);
    let mut g = guard(&mv, 3);
    assert_eq!(g.update(), BatteryState::Ok);
    assert_eq!(g.led.calls, 0);
}

// Готовий: три виміри поспіль 10.20 В (3.40 В/банку) - Low і світлодіод увімкнено.
#[test]
fn three_low_samples_give_low() {
    let mv = Cell::new(10200);
    let mut g = guard(&mv, 3);
    g.update();
    g.update();
    assert_eq!(g.update(), BatteryState::Low);
    assert!(g.led.on);
}

// Вправа 3а (★). Два низькі виміри - ще Ok, світлодіод не викликали (короткі просідання ігноруємо).
#[test]
fn two_low_samples_are_ignored() {
    todo!("two samples of 10200 mV -> Ok both times, no LED calls");
}

// Вправа 3б (★★). Просідання переривається: низький, низький, нормальний, низький, низький - ще Ok
// (лічильник почався заново). Ще один низький - Low.
#[test]
fn recovered_sample_restarts_counting() {
    todo!("10200, 10200, 12000, 10200, 10200 -> Ok; one more 10200 -> Low");
}

// Вправа 3в (★★). Межі: рівно 3500 мВ/банку (10500 для 3S) - ще Ok; 3499 (10497) - Low;
// рівно 3300 (9900) - Low, а не Critical; 3299 (9897) - Critical. Кожна межа - CONFIRM_SAMPLES
// вимірів поспіль на НОВОМУ сторожі.
#[test]
fn thresholds_are_exact() {
    todo!("check the four threshold voltages");
}

// Вправа 3г (★★). Low не повертається в Ok, навіть якщо напруга знову висока (батарея під
// навантаженням "відскакує" - довіряти цьому не можна). А з Low у Critical - переходить.
#[test]
fn state_never_improves() {
    todo!("Low + high voltage -> stays Low; then 9600 mV x3 -> Critical");
}

// Вправа 3д (★★★). Помилка конфігурації: cells = 0 -> одразу Critical і світлодіод, без ділення
// на нуль (воно б запанікувало). Світлодіод вмикається один раз, а не на кожному вимірі.
#[test]
fn zero_cells_is_critical() {
    todo!("cells = 0 -> Critical, LED on exactly once");
}

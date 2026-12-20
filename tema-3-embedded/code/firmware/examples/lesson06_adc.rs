//! Урок 6. АЦП: потенціометр на A0 і напруга батареї 3S на A1 через дільник 33 кОм / 10 кОм.
//! Схема: потенціометр - крайні виводи на 3V3 і GND, середній -> A0 (PA0 = ADC1_IN0).
//!        батарея (+) -> 33 кОм -> A1 (PA1 = ADC1_IN1) -> 10 кОм -> GND; мінус батареї -> GND Nucleo.
//! Без батареї з'єднай A1 з GND, інакше побачиш "шум" висячого входу.
//! Запуск: cargo run --release --example lesson06_adc
//!
//! Усі розрахунки - у цілих мілівольтах (без f32): так роблять у прошивках, де немає FPU.
#![no_std]
#![no_main]

use defmt::info;
use embassy_stm32::adc::{Adc, SampleTime};
use embassy_time::{Duration, Instant};
use firmware::board;
use {defmt_rtt as _, panic_probe as _};

const VREF_MV: u32 = 3300; // опорна напруга АЦП (VDDA на Nucleo)
const ADC_MAX: u32 = 4095; // 12 біт: 0..4095
const R_TOP_OHM: u32 = 33_000; // верхній резистор дільника
const R_BOTTOM_OHM: u32 = 10_000; // нижній резистор дільника
const CELLS: u32 = 3; // 3S LiPo
const CELL_EMPTY_MV: u32 = 3500; // 0 %
const CELL_FULL_MV: u32 = 4200; // 100 %
const AVG_SIZE: usize = 16;

/// Ковзне середнє на кільцевому буфері (тема 2) - прибирає шум АЦП.
#[derive(Default)]
struct MovingAverage {
    buf: [u16; AVG_SIZE],
    index: usize,
    count: usize,
    sum: u32,
}

impl MovingAverage {
    fn add(&mut self, value: u16) -> u16 {
        if self.count == AVG_SIZE {
            self.sum -= u32::from(self.buf[self.index]); // викидаємо найстаріше значення
        } else {
            self.count += 1;
        }
        self.buf[self.index] = value;
        self.sum += u32::from(value);
        self.index = (self.index + 1) % AVG_SIZE;
        (self.sum / self.count as u32) as u16
    }
}

fn adc_to_mv(raw: u16) -> u32 {
    u32::from(raw) * VREF_MV / ADC_MAX
}

/// Uбат = Uвих * (R1 + R2) / R2 = Uвих * 4.3
fn battery_mv(raw: u16) -> u32 {
    adc_to_mv(raw) * (R_TOP_OHM + R_BOTTOM_OHM) / R_BOTTOM_OHM
}

fn battery_percent(bat_mv: u32) -> u32 {
    let cell = (bat_mv / CELLS).clamp(CELL_EMPTY_MV, CELL_FULL_MV);
    let span = CELL_FULL_MV - CELL_EMPTY_MV;
    ((cell - CELL_EMPTY_MV) * 100 + span / 2) / span // + половина дільника = округлення
}

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = board::init();
    let mut adc = Adc::new(p.ADC1); // 12 біт; частоту АЦП embassy вибирає сам (не більше 36 МГц)
    let mut pot_pin = p.PA0; // драйвер АЦП сам переведе пін в аналоговий режим
    let mut bat_pin = p.PA1;

    info!("Урок 6: АЦП");
    let mut pot_avg = MovingAverage::default();
    let mut bat_avg = MovingAverage::default();
    let (mut pot_raw, mut bat_raw) = (0, 0);
    let mut last_sample = Instant::now();
    let mut last_print = Instant::now();
    loop {
        // Вимірюємо кожні 10 мс і усереднюємо 16 останніх відліків
        if last_sample.elapsed() >= Duration::from_millis(10) {
            last_sample = Instant::now();
            // довга вибірка (480 тактів) - стабільніше з дільником 10 кОм
            pot_raw = pot_avg.add(adc.blocking_read(&mut pot_pin, SampleTime::CYCLES480));
            bat_raw = bat_avg.add(adc.blocking_read(&mut bat_pin, SampleTime::CYCLES480));
        }
        // Друкуємо двічі на секунду
        if last_print.elapsed() >= Duration::from_millis(500) {
            last_print = Instant::now();
            let pot = adc_to_mv(pot_raw);
            let bat = battery_mv(bat_raw);
            info!(
                "POT raw={=u16} U={}.{:02} В | BAT raw={=u16} U={}.{:02} В ({} мВ/банка) {}%",
                pot_raw,
                pot / 1000,
                pot % 1000 / 10,
                bat_raw,
                bat / 1000,
                bat % 1000 / 10,
                bat / CELLS,
                battery_percent(bat)
            );
        }
    }
}

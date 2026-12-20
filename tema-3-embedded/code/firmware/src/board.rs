//! Обв'язка Nucleo-F446RE, однакова для уроків 3-14: тактування 84 МГц і назви пінів.

use embassy_stm32::rcc::{AHBPrescaler, APBPrescaler, Pll, PllMul, PllPDiv, PllPreDiv, PllQDiv, PllSource, Sysclk};
use embassy_stm32::{Config, Peripherals};

/// Частота ядра, яку налаштовує `init()`.
pub const SYSCLK_HZ: u32 = 84_000_000;

/// HSI 16 МГц / M(8) = 2 МГц * N(168) = 336 МГц / P(4) = 84 МГц; APB1 42 МГц, APB2 84 МГц.
pub fn config() -> Config {
    let mut config = Config::default();
    config.rcc.hsi = true;
    config.rcc.pll_src = PllSource::HSI;
    config.rcc.pll = Some(Pll {
        prediv: PllPreDiv::DIV8,
        mul: PllMul::MUL168,
        divp: Some(PllPDiv::DIV4),
        divq: Some(PllQDiv::DIV7), // 336 / 7 = 48 МГц (USB), тут не використовуємо
        divr: None,
    });
    config.rcc.sys = Sysclk::PLL1_P;
    config.rcc.ahb_pre = AHBPrescaler::DIV1;
    config.rcc.apb1_pre = APBPrescaler::DIV2; // максимум APB1 - 45 МГц
    config.rcc.apb2_pre = APBPrescaler::DIV1;
    config
}

/// Перший рядок кожної прошивки: тактування 84 МГц, таймер для embassy-time, доступ до периферії.
pub fn init() -> Peripherals {
    embassy_stm32::init(config())
}

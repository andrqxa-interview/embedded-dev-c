//! Тонкий шар доступу до заліза (HAL курсу). Логіка (battery_guard) знає тільки цей трейт.
//!
//! На платі його реалізує драйвер embassy (тема 3), наприклад так:
//!
//! ```text
//! impl Led for embassy_stm32::gpio::Output<'_> {
//!     fn set(&mut self, on: bool) {
//!         if on { self.set_high() } else { self.set_low() } // LD2 на Nucleo (PA5)
//!     }
//! }
//! ```
//!
//! У тестах на ПК - fake, що лише запам'ятовує виклики (tests/test_battery_guard.rs).

/// Світлодіод попередження оператора.
pub trait Led {
    fn set(&mut self, on: bool);
}

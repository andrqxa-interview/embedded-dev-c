// Урок 19. Бібліотека без std: лише core - збирається і для ПК, і для STM32.
// ПК:    rustc --edition 2024 --crate-type=lib nostd_lib.rs
// STM32: rustup target add thumbv7em-none-eabihf
//        rustc --edition 2024 --crate-type=lib --target thumbv7em-none-eabihf -O nostd_lib.rs
#![no_std]

use core::fmt::Write;
use core::sync::atomic::{AtomicU32, Ordering};

pub static PACKETS_SENT: AtomicU32 = AtomicU32::new(0);

/// Буфер фіксованого розміру, у який можна писати через write! - замість String.
pub struct FixedBuf<const N: usize> {
    data: [u8; N],
    len: usize,
}

impl<const N: usize> FixedBuf<N> {
    pub const fn new() -> Self {
        Self { data: [0; N], len: 0 }
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.data[..self.len]
    }
}

impl<const N: usize> Write for FixedBuf<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.len + s.len();
        if end > N {
            return Err(core::fmt::Error); // не влізло - помилка, а не переповнення
        }
        self.data[self.len..end].copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// Кадр телеметрії "ALT=120.5;BAT=87" у буфер без купи.
pub fn format_frame(buf: &mut FixedBuf<32>, alt_dm: i32, battery: u8) -> core::fmt::Result {
    PACKETS_SENT.fetch_add(1, Ordering::Relaxed);
    let a = alt_dm.unsigned_abs();
    let sign = if alt_dm < 0 { "-" } else { "" };
    write!(buf, "ALT={sign}{}.{};BAT={battery}", a / 10, a % 10)
}

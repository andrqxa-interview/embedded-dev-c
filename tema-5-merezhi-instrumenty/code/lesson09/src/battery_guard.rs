//! Сторож батареї: читає напругу, відсіює короткі просідання і вмикає попередження.
//! Напругу дає замикання-читач (на платі - АЦП, у тесті - fake), світлодіод - будь-який тип з трейтом Led.

use crate::hal::Led;

pub const LOW_MV_PER_CELL: u16 = 3500; // нижче - LOW (час повертатися)
pub const CRITICAL_MV_PER_CELL: u16 = 3300; // нижче - CRITICAL (сідати негайно)
pub const CONFIRM_SAMPLES: u32 = 3; // стільки вимірів поспіль, щоб повірити

/// Порядок варіантів важливий: Ok < Low < Critical (derive(PartialOrd) порівнює за порядком).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BatteryState {
    Ok,
    Low,
    Critical,
}

pub struct BatteryGuard<R, L> {
    read_mv: R,
    cells: u16,
    pub led: L, // pub - щоб тест міг подивитися, що "бачив" fake
    state: BatteryState,
    candidate: BatteryState, // що показують останні виміри
    candidate_count: u32,    // скільки вимірів поспіль показують candidate
}

impl<R: FnMut() -> u16, L: Led> BatteryGuard<R, L> {
    pub fn new(read_mv: R, cells: u16, led: L) -> Self {
        BatteryGuard {
            read_mv,
            cells,
            led,
            state: BatteryState::Ok,
            candidate: BatteryState::Ok,
            candidate_count: 0,
        }
    }

    /// Один вимір. Стан стає гіршим лише після CONFIRM_SAMPLES вимірів поспіль (короткі просідання
    /// під навантаженням ігноруються) і назад до кращого не повертається. При переході в Low або
    /// Critical вмикає світлодіод. cells == 0 - одразу Critical (безпечніше, і без ділення на нуль).
    pub fn update(&mut self) -> BatteryState {
        if self.cells == 0 {
            if self.state != BatteryState::Critical {
                self.state = BatteryState::Critical;
                self.led.set(true);
            }
            return self.state;
        }
        let now = classify((self.read_mv)() / self.cells);
        if now == self.candidate {
            self.candidate_count += 1;
        } else {
            self.candidate = now;
            self.candidate_count = 1;
        }
        if self.candidate > self.state && self.candidate_count >= CONFIRM_SAMPLES {
            self.state = self.candidate;
            self.led.set(true);
        }
        self.state
    }
}

fn classify(per_cell_mv: u16) -> BatteryState {
    if per_cell_mv < CRITICAL_MV_PER_CELL {
        BatteryState::Critical
    } else if per_cell_mv < LOW_MV_PER_CELL {
        BatteryState::Low
    } else {
        BatteryState::Ok
    }
}

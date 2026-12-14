// battery.rs - модуль "батарея": тип Battery і його методи.
// Публічне (pub) - те, що бачать інші модулі. Решта - приватне.

#[derive(Debug)]
pub struct Battery {
    cells: u8,         // кількість банок (4 для 4S); поле приватне
    capacity_mah: u32, // ємність, мА·год
    used_mah: u32,     // скільки вже витрачено, мА·год
}

impl Battery {
    /// Нова повна батарея ("конструктор" - звичайна асоційована функція).
    pub fn new(cells: u8, capacity_mah: u32) -> Self {
        Self { cells, capacity_mah, used_mah: 0 }
    }

    /// Витратити mah мА·год (не більше, ніж є).
    pub fn consume(&mut self, mah: u32) {
        self.used_mah = clamp(self.used_mah.saturating_add(mah), 0, self.capacity_mah);
    }

    /// Залишок заряду у відсотках 0..=100.
    pub fn percent(&self) -> u32 {
        if self.capacity_mah == 0 {
            return 0;
        }
        let left = self.capacity_mah - self.used_mah;
        left * 100 / self.capacity_mah
    }

    /// Чи час повертатися (заряд нижче 30%).
    pub fn is_low(&self) -> bool {
        self.percent() < 30
    }

    pub fn cells(&self) -> u8 {
        self.cells
    }
}

// Приватна функція модуля: з example.rs її не видно
fn clamp(value: u32, low: u32, high: u32) -> u32 {
    value.max(low).min(high)
}

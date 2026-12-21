//! Барометр Bosch BMP280 по I2C. Формули компенсації - цілочисельні, з даташиту (розділ 8.2, 64-бітний тиск).

use embedded_hal::i2c::I2c;

use crate::Error;

pub const ADDR_LOW: u8 = 0x76; // SDO = GND
pub const ADDR_HIGH: u8 = 0x77; // SDO = VCC
pub const REG_CALIB: u8 = 0x88; // 24 байти калібрувальних коефіцієнтів (little-endian)
pub const REG_ID: u8 = 0xD0; // має бути 0x58
pub const REG_CTRL: u8 = 0xF4; // osrs_t | osrs_p | mode
pub const REG_CONFIG: u8 = 0xF5; // t_sb | filter
pub const REG_DATA: u8 = 0xF7; // 6 байтів: press msb, lsb, xlsb, temp msb, lsb, xlsb
pub const CHIP_ID: u8 = 0x58;

/// Калібрувальні коефіцієнти: у кожного екземпляра датчика свої, записані на заводі.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Calib {
    pub t1: u16,
    pub t2: i16,
    pub t3: i16,
    pub p1: u16,
    pub p2: i16,
    pub p3: i16,
    pub p4: i16,
    pub p5: i16,
    pub p6: i16,
    pub p7: i16,
    pub p8: i16,
    pub p9: i16,
}

impl Calib {
    pub fn parse(raw: &[u8; 24]) -> Self {
        let u = |i: usize| u16::from_le_bytes([raw[i], raw[i + 1]]);
        let s = |i: usize| i16::from_le_bytes([raw[i], raw[i + 1]]);
        Self {
            t1: u(0),
            t2: s(2),
            t3: s(4),
            p1: u(6),
            p2: s(8),
            p3: s(10),
            p4: s(12),
            p5: s(14),
            p6: s(16),
            p7: s(18),
            p8: s(20),
            p9: s(22),
        }
    }

    /// Температура в сотих °C і t_fine - "тонка" температура, потрібна для тиску.
    pub fn compensate_t(&self, adc_t: i32) -> (i32, i32) {
        let t1 = i32::from(self.t1);
        let var1 = (((adc_t >> 3) - (t1 << 1)) * i32::from(self.t2)) >> 11;
        let d = (adc_t >> 4) - t1;
        let var2 = (((d * d) >> 12) * i32::from(self.t3)) >> 14;
        let t_fine = var1 + var2;
        ((t_fine * 5 + 128) >> 8, t_fine)
    }

    /// Тиск у Па * 256 (формат Q24.8): приклад з даташиту 25767233 / 256 = 100653.25 Па.
    pub fn compensate_p(&self, adc_p: i32, t_fine: i32) -> u32 {
        let mut var1 = i64::from(t_fine) - 128_000;
        let mut var2 = var1 * var1 * i64::from(self.p6);
        var2 += (var1 * i64::from(self.p5)) << 17;
        var2 += i64::from(self.p4) << 35;
        var1 = ((var1 * var1 * i64::from(self.p3)) >> 8) + ((var1 * i64::from(self.p2)) << 12);
        var1 = (((1i64 << 47) + var1) * i64::from(self.p1)) >> 33;
        if var1 == 0 {
            return 0; // захист від ділення на нуль
        }
        let mut p = 1_048_576 - i64::from(adc_p);
        p = (((p << 31) - var2) * 3125) / var1;
        let var1 = (i64::from(self.p9) * (p >> 13) * (p >> 13)) >> 25;
        let var2 = (i64::from(self.p8) * p) >> 19;
        (((p + var1 + var2) >> 8) + (i64::from(self.p7) << 4)) as u32
    }
}

/// Одне вимірювання.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measurement {
    /// Соті °C: 2508 = 25.08 °C.
    pub temp_centi: i32,
    /// Па * 256.
    pub press_q24_8: u32,
}

impl Measurement {
    pub fn pressure_pa(&self) -> f32 {
        self.press_q24_8 as f32 / 256.0
    }
}

/// Драйвер не володіє шиною: її передають у кожен виклик, тож на одній I2C живуть кілька датчиків.
pub struct Bmp280 {
    addr: u8,
    cal: Calib,
}

impl Bmp280 {
    /// Перевірити chip id, прочитати калібрування, увімкнути неперервні вимірювання.
    pub fn new<I: I2c>(i2c: &mut I, addr: u8) -> Result<Self, Error<I::Error>> {
        let mut id = [0];
        i2c.write_read(addr, &[REG_ID], &mut id)
            .map_err(Error::I2c)?;
        if id[0] != CHIP_ID {
            return Err(Error::WrongChip(id[0])); // 0x60 = BME280 (схожий, але інший чип), 0x55 = BMP180
        }
        let mut raw = [0; 24];
        i2c.write_read(addr, &[REG_CALIB], &mut raw)
            .map_err(Error::I2c)?;
        // config: t_sb = 0.5 мс (000), фільтр IIR x16 (100) -> 0b000_100_00
        i2c.write(addr, &[REG_CONFIG, 0b000_100_00])
            .map_err(Error::I2c)?;
        // ctrl_meas: osrs_t = x2 (010), osrs_p = x16 (101), mode = normal (11)
        i2c.write(addr, &[REG_CTRL, 0b010_101_11])
            .map_err(Error::I2c)?;
        Ok(Self {
            addr,
            cal: Calib::parse(&raw),
        })
    }

    pub fn read<I: I2c>(&self, i2c: &mut I) -> Result<Measurement, I::Error> {
        let mut d = [0; 6];
        i2c.write_read(self.addr, &[REG_DATA], &mut d)?;
        // 20-бітні значення: msb << 12 | lsb << 4 | xlsb >> 4
        let raw20 =
            |m: u8, l: u8, x: u8| (i32::from(m) << 12) | (i32::from(l) << 4) | (i32::from(x) >> 4);
        let (temp_centi, t_fine) = self.cal.compensate_t(raw20(d[3], d[4], d[5]));
        let press_q24_8 = self.cal.compensate_p(raw20(d[0], d[1], d[2]), t_fine);
        Ok(Measurement {
            temp_centi,
            press_q24_8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_i2c::FakeI2c;

    // Приклад з даташиту Bosch BMP280
    const CAL: Calib = Calib {
        t1: 27504,
        t2: 26435,
        t3: -1000,
        p1: 36477,
        p2: -10685,
        p3: 3024,
        p4: 2855,
        p5: 140,
        p6: -7,
        p7: 15500,
        p8: -14600,
        p9: 6000,
    };

    #[test]
    fn datasheet_example() {
        let (t, t_fine) = CAL.compensate_t(519_888);
        assert_eq!((t, t_fine), (2508, 128_422));
        assert_eq!(CAL.compensate_p(415_148, t_fine), 25_767_233);
    }

    #[test]
    fn p1_zero_does_not_divide_by_zero() {
        assert_eq!(Calib { p1: 0, ..CAL }.compensate_p(415_148, 128_422), 0);
    }

    #[test]
    fn init_and_read_over_i2c() {
        let mut bus = FakeI2c::new(ADDR_LOW);
        bus.regs[usize::from(REG_ID)] = CHIP_ID;
        let c = CAL;
        let words = [
            c.t1,
            c.t2 as u16,
            c.t3 as u16,
            c.p1,
            c.p2 as u16,
            c.p3 as u16,
            c.p4 as u16,
        ];
        let words2 = [
            c.p5 as u16,
            c.p6 as u16,
            c.p7 as u16,
            c.p8 as u16,
            c.p9 as u16,
        ];
        for (i, w) in words.iter().chain(&words2).enumerate() {
            let at = usize::from(REG_CALIB) + 2 * i;
            bus.regs[at..at + 2].copy_from_slice(&w.to_le_bytes());
        }
        // 415148 і 519888 як 20-бітні значення: зсув на 4 біти вліво, по байту
        let p = 415_148u32 << 4;
        let t = 519_888u32 << 4;
        let data = [
            (p >> 16) as u8,
            (p >> 8) as u8,
            p as u8,
            (t >> 16) as u8,
            (t >> 8) as u8,
            t as u8,
        ];
        bus.regs[usize::from(REG_DATA)..usize::from(REG_DATA) + 6].copy_from_slice(&data);

        let bmp = Bmp280::new(&mut bus, ADDR_LOW).unwrap();
        assert_eq!(
            bus.regs[usize::from(REG_CTRL)],
            0x57,
            "normal mode, osrs_t x2, osrs_p x16"
        );
        let m = bmp.read(&mut bus).unwrap();
        assert_eq!(
            m,
            Measurement {
                temp_centi: 2508,
                press_q24_8: 25_767_233
            }
        );
    }

    #[test]
    fn wrong_chip_is_reported() {
        let mut bus = FakeI2c::new(ADDR_LOW);
        bus.regs[usize::from(REG_ID)] = 0x60; // BME280
        assert!(matches!(
            Bmp280::new(&mut bus, ADDR_LOW),
            Err(Error::WrongChip(0x60))
        ));
    }
}

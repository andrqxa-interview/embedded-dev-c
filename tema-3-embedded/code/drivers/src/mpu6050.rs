//! IMU InvenSense MPU-6050 по I2C. Регістри - з "MPU-6000/MPU-6050 Register Map and Descriptions".

use embedded_hal::delay::DelayNs;
use embedded_hal::i2c::I2c;

use crate::Error;

pub const ADDR: u8 = 0x68; // AD0 = GND; 0x69, якщо AD0 = VCC
pub const REG_SMPLRT: u8 = 0x19;
pub const REG_CONFIG: u8 = 0x1A;
pub const REG_GYRO_CFG: u8 = 0x1B;
pub const REG_ACCEL_CFG: u8 = 0x1C;
pub const REG_ACCEL_X_H: u8 = 0x3B; // звідси 14 байтів: accel XYZ, temp, gyro XYZ (старший байт першим)
pub const REG_PWR_MGMT1: u8 = 0x6B;
pub const REG_WHO_AM_I: u8 = 0x75; // має повернути 0x68
pub const ACCEL_LSB_PER_G: f32 = 16384.0; // діапазон ±2 g
pub const GYRO_LSB_PER_DPS: f32 = 131.0; // діапазон ±250 °/с

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Raw {
    pub ax: i16,
    pub ay: i16,
    pub az: i16,
    pub temp: i16,
    pub gx: i16,
    pub gy: i16,
    pub gz: i16,
}

impl Raw {
    /// 14 байтів big-endian -> значення.
    pub fn parse(b: &[u8; 14]) -> Self {
        let v = |i: usize| i16::from_be_bytes([b[i], b[i + 1]]);
        Self {
            ax: v(0),
            ay: v(2),
            az: v(4),
            temp: v(6),
            gx: v(8),
            gy: v(10),
            gz: v(12),
        }
    }
}

/// Перевірити WHO_AM_I, розбудити, налаштувати діапазони.
pub fn init<I: I2c>(i2c: &mut I, delay: &mut impl DelayNs) -> Result<(), Error<I::Error>> {
    let mut id = [0];
    i2c.write_read(ADDR, &[REG_WHO_AM_I], &mut id)
        .map_err(Error::I2c)?;
    if id[0] != 0x68 {
        return Err(Error::WrongChip(id[0])); // MPU-6500 = 0x70, підробка... - регістри можуть відрізнятися
    }
    // Після ввімкнення MPU-6050 "спить" (біт SLEEP = 1). 0x01: прокинутись, такт від гіроскопа X
    i2c.write(ADDR, &[REG_PWR_MGMT1, 0x01])
        .map_err(Error::I2c)?;
    delay.delay_ms(10);
    for (reg, value) in [
        (REG_CONFIG, 0x03),    // цифровий ФНЧ ~44 Гц
        (REG_SMPLRT, 0x09),    // 1 кГц / (1 + 9) = 100 Гц
        (REG_GYRO_CFG, 0x00),  // ±250 °/с
        (REG_ACCEL_CFG, 0x00), // ±2 g
    ] {
        i2c.write(ADDR, &[reg, value]).map_err(Error::I2c)?;
    }
    Ok(())
}

/// Прочитати 14 байтів одним запитом і розібрати.
pub fn read<I: I2c>(i2c: &mut I) -> Result<Raw, I::Error> {
    let mut buf = [0; 14];
    i2c.write_read(ADDR, &[REG_ACCEL_X_H], &mut buf)?;
    Ok(Raw::parse(&buf))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_i2c::FakeI2c;

    struct NoDelay;
    impl DelayNs for NoDelay {
        fn delay_ns(&mut self, _ns: u32) {}
    }

    #[test]
    fn parse_big_endian() {
        let b = [
            0x40, 0x00, 0xFF, 0xFE, 0x80, 0x00, 0, 1, 0, 0, 0, 0, 0x01, 0x00,
        ];
        let r = Raw::parse(&b);
        assert_eq!(
            (r.ax, r.ay, r.az, r.temp, r.gz),
            (16384, -2, -32768, 1, 256)
        );
    }

    #[test]
    fn init_wakes_up_and_checks_id() {
        let mut bus = FakeI2c::new(ADDR);
        bus.regs[usize::from(REG_PWR_MGMT1)] = 0x40; // SLEEP після ввімкнення
        assert_eq!(init(&mut bus, &mut NoDelay), Err(Error::WrongChip(0)));
        bus.regs[usize::from(REG_WHO_AM_I)] = 0x68;
        assert_eq!(init(&mut bus, &mut NoDelay), Ok(()));
        assert_eq!(bus.regs[usize::from(REG_PWR_MGMT1)], 0x01);
        assert_eq!(bus.regs[usize::from(REG_SMPLRT)], 0x09);
    }
}

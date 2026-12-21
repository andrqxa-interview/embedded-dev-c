//! Магнітометр QST QMC5883L по I2C.
//! Увага: на модулях "GY-271" стоїть або HMC5883L (адреса 0x1E), або QMC5883L (0x0D) - регістри різні!

use embedded_hal::i2c::I2c;

pub const ADDR: u8 = 0x0D;
pub const REG_DATA: u8 = 0x00; // 6 байтів: X LSB, X MSB, Y LSB, Y MSB, Z LSB, Z MSB
pub const REG_CTRL1: u8 = 0x09; // OSR | RNG | ODR | MODE
pub const REG_SETRST: u8 = 0x0B; // рекомендовано записати 0x01

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Raw {
    pub x: i16,
    pub y: i16,
    pub z: i16,
}

pub fn init<I: I2c>(i2c: &mut I) -> Result<(), I::Error> {
    i2c.write(ADDR, &[REG_SETRST, 0x01])?;
    // CTRL1: OSR = 512 (00), RNG = 8 Гс (01), ODR = 200 Гц (11), MODE = неперервний (01)
    i2c.write(ADDR, &[REG_CTRL1, 0b00_01_11_01])
}

pub fn read<I: I2c>(i2c: &mut I) -> Result<Raw, I::Error> {
    let mut d = [0; 6];
    i2c.write_read(ADDR, &[REG_DATA], &mut d)?;
    // На відміну від MPU-6050, тут МОЛОДШИЙ байт першим (little-endian)
    let v = |i: usize| i16::from_le_bytes([d[i], d[i + 1]]);
    Ok(Raw {
        x: v(0),
        y: v(2),
        z: v(4),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_i2c::FakeI2c;

    #[test]
    fn init_and_read_little_endian() {
        let mut bus = FakeI2c::new(ADDR);
        init(&mut bus).unwrap();
        assert_eq!(bus.regs[usize::from(REG_CTRL1)], 0x1D);
        bus.regs[..6].copy_from_slice(&[0x00, 0x01, 0xFE, 0xFF, 0x10, 0x00]);
        assert_eq!(
            read(&mut bus).unwrap(),
            Raw {
                x: 256,
                y: -2,
                z: 16
            }
        );
    }
}

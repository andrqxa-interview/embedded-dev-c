//! Імітація I2C-пристрою для тестів на ПК: 256 регістрів з автоінкрементом адреси, як у датчиків.

use core::convert::Infallible;
use embedded_hal::i2c::{ErrorType, I2c, Operation};

pub struct FakeI2c {
    pub addr: u8,
    pub regs: [u8; 256],
    pointer: u8,
}

impl FakeI2c {
    pub fn new(addr: u8) -> Self {
        Self {
            addr,
            regs: [0; 256],
            pointer: 0,
        }
    }
}

impl ErrorType for FakeI2c {
    type Error = Infallible;
}

impl I2c for FakeI2c {
    fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Infallible> {
        assert_eq!(address, self.addr, "звернення не до того пристрою");
        for op in operations {
            match op {
                Operation::Write(bytes) => {
                    if let Some((&reg, data)) = bytes.split_first() {
                        self.pointer = reg; // перший байт запису - номер регістра
                        for &b in data {
                            self.regs[usize::from(self.pointer)] = b;
                            self.pointer = self.pointer.wrapping_add(1);
                        }
                    }
                }
                Operation::Read(buf) => {
                    for b in buf.iter_mut() {
                        *b = self.regs[usize::from(self.pointer)];
                        self.pointer = self.pointer.wrapping_add(1);
                    }
                }
            }
        }
        Ok(())
    }
}

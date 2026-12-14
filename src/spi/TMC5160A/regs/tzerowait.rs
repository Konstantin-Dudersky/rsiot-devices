use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// Defines the waiting time after ramping down 0…(2^16)-1 * to zero velocity before next movement
/// or 512 tCLK direction inversion can start
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct TZEROWAIT {
    /// Motor stop velocity
    pub value: u16,
}

impl TZEROWAIT {
    /// Addess
    pub const ADDRESS: u8 = 0x2C;

    /// Команды SPI для записи значения
    pub fn op_write(&self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);
        bits[0..=15].store_le(self.value);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }
}

impl From<&TZEROWAIT> for u16 {
    fn from(value: &TZEROWAIT) -> Self {
        value.value
    }
}

impl From<TZEROWAIT> for u16 {
    fn from(value: TZEROWAIT) -> Self {
        Self::from(&value)
    }
}

impl From<u16> for TZEROWAIT {
    fn from(value: u16) -> Self {
        Self { value }
    }
}

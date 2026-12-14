use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x28 - Deceleration between VMAX and V1
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct DMAX {
    /// Deceleration between VMAX and V1
    pub value: u16,
}

impl DMAX {
    /// Addess
    pub const ADDRESS: u8 = 0x28;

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

impl From<&DMAX> for u16 {
    fn from(value: &DMAX) -> Self {
        value.value
    }
}

impl From<DMAX> for u16 {
    fn from(value: DMAX) -> Self {
        Self::from(&value)
    }
}

impl From<u16> for DMAX {
    fn from(value: u16) -> Self {
        Self { value }
    }
}

impl Default for DMAX {
    fn default() -> Self {
        Self { value: 1000 }
    }
}

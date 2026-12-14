use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x24 - First acceleration between VSTART and V1
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct A1 {
    /// First acceleration between VSTART and V1
    pub value: u16,
}

impl A1 {
    /// Addess
    pub const ADDRESS: u8 = 0x24;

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

impl From<&A1> for u16 {
    fn from(value: &A1) -> Self {
        value.value
    }
}

impl From<A1> for u16 {
    fn from(value: A1) -> Self {
        Self::from(&value)
    }
}

impl From<u16> for A1 {
    fn from(value: u16) -> Self {
        Self { value }
    }
}

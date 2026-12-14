use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x26 - Second acceleration between V1 and VMAX
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct AMAX {
    /// Значение AMAX
    pub value: u16,
}

impl AMAX {
    /// Addess
    pub const ADDRESS: u8 = 0x26;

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

impl From<&u16> for AMAX {
    fn from(value: &u16) -> Self {
        Self { value: *value }
    }
}

impl From<u16> for AMAX {
    fn from(value: u16) -> Self {
        Self::from(&value)
    }
}

impl From<&AMAX> for u16 {
    fn from(value: &AMAX) -> Self {
        value.value
    }
}

impl From<AMAX> for u16 {
    fn from(value: AMAX) -> Self {
        Self::from(&value)
    }
}

impl Default for AMAX {
    fn default() -> Self {
        Self { value: 1000 }
    }
}

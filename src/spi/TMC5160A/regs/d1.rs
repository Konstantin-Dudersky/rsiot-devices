use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x2A - Deceleration between V1 and VSTOP
///
/// Attention: Do not set 0 in positioning mode, even if V1=0!
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct D1 {
    /// Deceleration between V1 and VSTOP
    pub value: u16,
}

impl D1 {
    /// Addess
    pub const ADDRESS: u8 = 0x2A;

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

impl Default for D1 {
    fn default() -> Self {
        Self { value: 10 }
    }
}

impl From<&D1> for u16 {
    fn from(value: &D1) -> Self {
        value.value
    }
}

impl From<D1> for u16 {
    fn from(value: D1) -> Self {
        Self::from(&value)
    }
}

impl From<u16> for D1 {
    fn from(value: u16) -> Self {
        Self { value }
    }
}

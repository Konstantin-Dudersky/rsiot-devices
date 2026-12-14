use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x2B - Motor stop velocity
///
/// Hint: Set VSTOP ≥ VSTART to allow positioning for short distances
///
/// Attention: Do not set 0 in positioning mode, minimum 10 recommend, set >100 for faster ramp
/// termination!
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct VSTOP {
    /// Motor stop velocity
    pub value: u32,
}

impl VSTOP {
    /// Addess
    pub const ADDRESS: u8 = 0x2B;

    /// Команды SPI для записи значения
    pub fn op_write(&self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);
        bits[0..=17].store_le(self.value);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }
}

impl Default for VSTOP {
    fn default() -> Self {
        Self { value: 100 }
    }
}

impl From<&VSTOP> for u32 {
    fn from(value: &VSTOP) -> Self {
        value.value
    }
}

impl From<VSTOP> for u32 {
    fn from(value: VSTOP) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for VSTOP {
    fn from(value: u32) -> Self {
        Self { value }
    }
}

use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x15 - This velocity setting allows velocity dependent switching into a different chopper mode
/// and fullstepping to maximize torque.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct THIGH {
    /// При TSTEP ≤ THIGH включится другой режим
    pub value: u32,
}

impl THIGH {
    /// Addess
    pub const ADDRESS: u8 = 0x15;

    /// Команды SPI для записи значения
    pub fn op_write(&self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);
        bits[0..=19].store_le(self.value);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }
}

impl From<&THIGH> for u32 {
    fn from(value: &THIGH) -> Self {
        value.value
    }
}

impl From<THIGH> for u32 {
    fn from(value: THIGH) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for THIGH {
    fn from(value: u32) -> Self {
        Self { value }
    }
}

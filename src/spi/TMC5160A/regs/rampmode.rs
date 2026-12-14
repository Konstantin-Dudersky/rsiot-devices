use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x20 - Rampmode
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct RAMPMODE {
    /// RAMPMODE
    /// - 0: Positioning mode
    /// - 1: Velocitity mode to positive VMAX
    /// - 2: Velocitity mode to positive VMAX
    /// - 3: Hold mode
    pub value: u8,
}

impl RAMPMODE {
    /// Addess
    pub const ADDRESS: u8 = 0x20;

    /// Name
    pub const NAME: &str = "RAMPMODE";

    /// Команды SPI для записи значения
    pub fn op_write(self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);

        bits[0..=1].store_le(self.value);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }
}

impl From<&RAMPMODE> for u8 {
    fn from(value: &RAMPMODE) -> Self {
        value.value
    }
}

impl From<RAMPMODE> for u8 {
    fn from(value: RAMPMODE) -> Self {
        Self::from(&value)
    }
}

impl From<u8> for RAMPMODE {
    fn from(value: u8) -> Self {
        Self { value }
    }
}

use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x33 - Automatic commutation DcStep becomes enabled above velocity VDCMIN
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct VDCMIN {
    /// DcStep value
    pub value: u32,
}

impl VDCMIN {
    /// Addess
    pub const ADDRESS: u8 = 0x33;

    /// Команды SPI для записи значения
    pub fn op_write(&self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);
        bits[0..=22].store_le(self.value);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }
}

impl From<&VDCMIN> for u32 {
    fn from(value: &VDCMIN) -> Self {
        value.value
    }
}

impl From<VDCMIN> for u32 {
    fn from(value: VDCMIN) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for VDCMIN {
    fn from(value: u32) -> Self {
        Self { value }
    }
}

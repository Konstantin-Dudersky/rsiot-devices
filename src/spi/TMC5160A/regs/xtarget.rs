use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};
use tracing::warn;

use super::{SPI_STATUS, WRITE_OFFSET};

/// 0x2D - Target position for ramp mode
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct XTARGET {
    /// Target position for ramp mode
    pub value: i32,
}

impl XTARGET {
    /// Addess
    pub const ADDRESS: u8 = 0x2D;

    /// Команды SPI для чтения значения
    pub fn ops_read() -> [Operation; 2] {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS);

        req.swap(0, 4);
        req.swap(1, 3);

        [Operation::Write(req), Operation::Read { read_size: 5 }]
    }

    /// Команды SPI для записи значения
    pub fn op_write(&self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);
        bits[0..=31].store_le(self.value);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }

    /// Преобразование байт, полученных по SPI
    pub fn from_me_bytes(bytes: &[u8]) -> (Self, SPI_STATUS) {
        if bytes.len() != 5 {
            warn!("Incorrect length");
        }
        let req = [bytes[4], bytes[3], bytes[2], bytes[1], bytes[0]];
        let bits = req.view_bits::<Lsb0>();

        let xactual: i32 = bits[0..=31].load_le();
        let xactual = xactual.into();

        let spi_status: u8 = bits[32..=39].load_le();
        let spi_status = spi_status.into();

        (xactual, spi_status)
    }
}

impl From<&XTARGET> for i32 {
    fn from(value: &XTARGET) -> Self {
        value.value
    }
}

impl From<XTARGET> for i32 {
    fn from(value: XTARGET) -> Self {
        Self::from(&value)
    }
}

impl From<i32> for XTARGET {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

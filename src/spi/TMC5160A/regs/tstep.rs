use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};
use tracing::warn;

use super::SPI_STATUS;

/// 0x12 - Actual measured time between two 1/256 microsteps
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct TSTEP {
    /// Actual measured time between two 1/256 microsteps
    pub value: u32,
}

impl TSTEP {
    /// Addess
    pub const ADDRESS: u8 = 0x12;

    /// Name
    pub const NAME: &str = "TSTEP";

    /// Команды SPI для чтения значения
    pub fn ops_read() -> [Operation; 2] {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS);

        req.swap(0, 4);
        req.swap(1, 3);

        [Operation::Write(req), Operation::Read { read_size: 5 }]
    }

    /// Преобразование байт, полученных по SPI
    pub fn from_me_bytes(bytes: &[u8]) -> (Self, SPI_STATUS) {
        if bytes.len() != 5 {
            warn!("Incorrect length");
        }
        let req = [bytes[4], bytes[3], bytes[2], bytes[1], bytes[0]];
        let bits = req.view_bits::<Lsb0>();

        let drv_status = Self {
            value: bits[0..=19].load_le(),
        };

        let spi_status: u8 = bits[32..=39].load_le();
        let spi_status = spi_status.into();

        (drv_status, spi_status)
    }
}

impl From<&TSTEP> for u32 {
    fn from(value: &TSTEP) -> Self {
        value.value
    }
}

impl From<TSTEP> for u32 {
    fn from(value: TSTEP) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for TSTEP {
    fn from(value: u32) -> Self {
        Self { value }
    }
}

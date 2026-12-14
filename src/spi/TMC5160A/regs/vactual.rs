use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};
use tracing::warn;

use super::SPI_STATUS;

/// 0x22 - Actual motor velocity from ramp generator
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct VACTUAL {
    /// Actual motor velocity
    pub value: i32,
}

impl VACTUAL {
    /// Addess
    pub const ADDRESS: u8 = 0x22;

    /// Name
    pub const NAME: &str = "VACTUAL";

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
            value: bits[0..=23].load_le(),
        };

        let spi_status: u8 = bits[32..=39].load_le();
        let spi_status = spi_status.into();

        (drv_status, spi_status)
    }
}

impl From<&VACTUAL> for i32 {
    fn from(value: &VACTUAL) -> Self {
        value.value
    }
}

impl From<VACTUAL> for i32 {
    fn from(value: VACTUAL) -> Self {
        Self::from(&value)
    }
}

impl From<i32> for VACTUAL {
    fn from(value: i32) -> Self {
        Self { value }
    }
}

use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};
use tracing::warn;

use super::SPI_STATUS;

/// 0x0C - Offset calibration result
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct OFFSET_READ {
    /// Offset calibration result phase A
    pub phase_a: i8,

    /// Offset calibration result phase B
    pub phase_b: i8,
}

impl OFFSET_READ {
    /// Addess
    pub const ADDRESS: u8 = 0x0C;

    /// Name
    pub const NAME: &str = "OFFSET_READ";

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

        let self_u16: u16 = bits[0..=15].load_le();
        let offset_read = self_u16.into();

        let spi_status: u8 = bits[32..=39].load_le();
        let spi_status = spi_status.into();

        (offset_read, spi_status)
    }
}

impl From<&OFFSET_READ> for u16 {
    fn from(value: &OFFSET_READ) -> Self {
        let mut v: u16 = 0;
        let bits = v.view_bits_mut::<Lsb0>();

        bits[8..=15].store_le(value.phase_a);
        bits[0..=7].store_le(value.phase_b);

        v
    }
}

impl From<OFFSET_READ> for u16 {
    fn from(value: OFFSET_READ) -> Self {
        Self::from(&value)
    }
}

impl From<u16> for OFFSET_READ {
    fn from(value: u16) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            phase_a: bits[8..=15].load_le(),
            phase_b: bits[0..=7].load_le(),
        }
    }
}

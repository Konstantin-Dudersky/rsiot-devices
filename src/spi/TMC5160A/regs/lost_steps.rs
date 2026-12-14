use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};
use tracing::warn;

use super::SPI_STATUS;

/// 0x73 - Number of input steps skipped due to higher load in DcStep operation, if step input does
/// not stop when DC_OUT is low. This counter wraps around after 2^20 steps. Counts up or down
/// depending on direction. Only with SDMODE=1.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct LOST_STEPS {
    /// Number of input steps skipped due to higher load
    pub value: u32,
}

impl LOST_STEPS {
    /// Addess
    pub const ADDRESS: u8 = 0x73;

    /// Name
    pub const NAME: &str = "LOST_STEPS";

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

impl From<&LOST_STEPS> for u32 {
    fn from(value: &LOST_STEPS) -> Self {
        value.value
    }
}

impl From<LOST_STEPS> for u32 {
    fn from(value: LOST_STEPS) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for LOST_STEPS {
    fn from(value: u32) -> Self {
        Self { value }
    }
}

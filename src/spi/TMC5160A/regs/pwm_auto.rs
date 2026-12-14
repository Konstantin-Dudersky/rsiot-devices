use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};
use tracing::warn;

use super::SPI_STATUS;

/// 0x72 - These automatically generated values can be read out in order to determine a default /
/// power up setting for PWM_GRAD and PWM_OFS.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct PWM_AUTO {
    /// Automatically determined offset value
    pub PWM_OFS_AUTO: u8,

    /// Automatically gradient value
    pub PWM_GRAD_AUTO: u8,
}

impl PWM_AUTO {
    /// Addess
    pub const ADDRESS: u8 = 0x72;

    /// Name
    pub const NAME: &str = "PWM_AUTO";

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

        let self_u32: u32 = bits[0..=31].load_le();
        let pwm_scale = self_u32.into();

        let spi_status: u8 = bits[32..=39].load_le();
        let spi_status = spi_status.into();

        (pwm_scale, spi_status)
    }
}

impl From<&PWM_AUTO> for u32 {
    fn from(value: &PWM_AUTO) -> Self {
        let mut v: u32 = 0;
        let bits = v.view_bits_mut::<Lsb0>();

        bits[0..=7].store_le(value.PWM_OFS_AUTO);
        bits[16..=23].store_le(value.PWM_GRAD_AUTO);

        v
    }
}

impl From<PWM_AUTO> for u32 {
    fn from(value: PWM_AUTO) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for PWM_AUTO {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            PWM_OFS_AUTO: bits[0..=7].load_le(),
            PWM_GRAD_AUTO: bits[16..=23].load_le(),
        }
    }
}

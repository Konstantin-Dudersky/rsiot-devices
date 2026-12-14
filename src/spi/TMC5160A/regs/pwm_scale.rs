use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};
use tracing::warn;

use super::SPI_STATUS;

/// 0x71 - Results of StealthChop amplitude regulator
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct PWM_SCALE {
    /// Actual PWM duty cycle. This value is used for scaling the values CUR_A and CUR_B read from
    /// the sine wave table.
    pub PWM_SCALE_SUM: u8,

    /// Offset added to the calculated PWM duty cycle. This is the result of the automatic amplitude
    /// regulation based on current measurement.
    pub PWM_SCALE_AUTO: u16,
}

impl PWM_SCALE {
    /// Addess
    pub const ADDRESS: u8 = 0x71;

    /// Name
    pub const NAME: &str = "PWM_SCALE";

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

impl From<&PWM_SCALE> for u32 {
    fn from(value: &PWM_SCALE) -> Self {
        let mut v: u32 = 0;
        let bits = v.view_bits_mut::<Lsb0>();

        bits[0..=7].store_le(value.PWM_SCALE_SUM);
        bits[16..=24].store_le(value.PWM_SCALE_AUTO);

        v
    }
}

impl From<PWM_SCALE> for u32 {
    fn from(value: PWM_SCALE) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for PWM_SCALE {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            PWM_SCALE_SUM: bits[0..=7].load_le(),
            PWM_SCALE_AUTO: bits[16..=24].load_le(),
        }
    }
}

use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// Status of various system and algorithm parameters
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct ALGO_STATUS {
    /// 16-bit value indicating applied Modulation index
    pub VOLT_MAG: u16,

    /// 12-bit value indicating decoded Duty command in PWM/Analog mode
    pub DUTY_CMD: u16,

    /// 1 indicates GUI can control the register 0 indicates GUI is still copying default parameters
    /// from shadow memory
    pub SYS_ENABLE_FLAG: bool,
}

impl ALGO_STATUS {
    /// Offset address
    pub const ADDRESS: u16 = 0xE4;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "ALGO_STATUS";

    /// Decode raw data from LSB bytes
    pub fn from_le_bytes(raw: &[u8]) -> Result<Self, Error> {
        let Ok(raw) = raw.try_into() else {
            return Err(Error::InvalidLengthForDecode {
                register: Self::NAME,
                current_length: raw.len(),
                expected_length: Self::LENGTH,
            });
        };

        let raw = u32::from_le_bytes(raw);

        Ok(raw.into())
    }

    /// Операция чтения
    pub fn op_read() -> Result<Operation, Error> {
        Ok(Operation::WriteRead {
            write_data: ControlWord {
                is_read_operation: true,
                crc_en: false,
                length: Self::LENGTH,
                address: Self::ADDRESS,
            }
            .to_le_bytes()?,
            read_size: Self::LENGTH,
        })
    }
}

impl From<ALGO_STATUS> for u32 {
    fn from(value: ALGO_STATUS) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[16..=31].store_le(value.VOLT_MAG);
        bits[4..=15].store_le(value.DUTY_CMD);
        bits.set(2, value.SYS_ENABLE_FLAG);

        raw
    }
}

impl From<u32> for ALGO_STATUS {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            VOLT_MAG: bits[16..=31].load_le(),
            DUTY_CMD: bits[4..=15].load_le(),
            SYS_ENABLE_FLAG: bits[2],
        }
    }
}

impl From<ALGO_STATUS> for canopen_std_types::Value {
    fn from(value: ALGO_STATUS) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for ALGO_STATUS {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => ALGO_STATUS);
impl_from!(ALGO_STATUS => u32, canopen_std_types::Value);
impl_try_from!(canopen_std_types::Value => ALGO_STATUS;
    Error = canopen_std_types::Error);

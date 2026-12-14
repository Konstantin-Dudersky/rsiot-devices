use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// Status of various motor parameters
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct MTR_PARAMS {
    /// 8-bit value indicating measured BEMF constant
    pub MOTOR_BEMF_CONST: u8,
}

impl MTR_PARAMS {
    /// Offset address
    pub const ADDRESS: u16 = 0xE6;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "MTR_PARAMS";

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

impl From<MTR_PARAMS> for u32 {
    fn from(value: MTR_PARAMS) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();
        bits[16..=23].store_le(value.MOTOR_BEMF_CONST);
        raw
    }
}

impl From<u32> for MTR_PARAMS {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            MOTOR_BEMF_CONST: bits[16..=23].load_le(),
        }
    }
}

impl From<MTR_PARAMS> for canopen_std_types::Value {
    fn from(value: MTR_PARAMS) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for MTR_PARAMS {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => MTR_PARAMS);
impl_from!(MTR_PARAMS => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => MTR_PARAMS;
    Error = canopen_std_types::Error);

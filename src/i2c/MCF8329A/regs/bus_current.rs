use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// Calculated Supply Current Register
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct BUS_CURRENT {
    /// Bus current
    pub BUS_CURRENT: f32,
}

impl BUS_CURRENT {
    /// Offset address
    pub const ADDRESS: u16 = 0x40E;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "BUS_CURRENT";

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

impl From<BUS_CURRENT> for u32 {
    fn from(value: BUS_CURRENT) -> Self {
        value.BUS_CURRENT as u32
    }
}

impl From<u32> for BUS_CURRENT {
    fn from(value: u32) -> Self {
        Self {
            BUS_CURRENT: value as f32,
        }
    }
}

impl From<BUS_CURRENT> for canopen_std_types::Value {
    fn from(value: BUS_CURRENT) -> Self {
        canopen_std_types::Value::Real32(value.BUS_CURRENT)
    }
}

impl TryFrom<canopen_std_types::Value> for BUS_CURRENT {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let BUS_CURRENT = value.get_real32()?;
        Ok(Self { BUS_CURRENT })
    }
}

impl_from!(u32 => BUS_CURRENT);
impl_from!(BUS_CURRENT => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => BUS_CURRENT;
    Error = canopen_std_types::Error);

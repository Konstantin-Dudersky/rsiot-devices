use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::Error;

/// Supply voltage register
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct FG_SPEED_FDBK {
    /// value indicating absolute value of estimated rotor speed
    pub speed: f32,
}

impl FG_SPEED_FDBK {
    /// Offset address
    pub const ADDRESS: u16 = 0x19C;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "FG_SPEED_FDBK";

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

        let speed = raw as f32;

        Ok(Self { speed })
    }
}

impl From<FG_SPEED_FDBK> for u32 {
    fn from(value: FG_SPEED_FDBK) -> Self {
        value.speed as u32
    }
}

impl From<u32> for FG_SPEED_FDBK {
    fn from(value: u32) -> Self {
        Self {
            speed: value as f32,
        }
    }
}

impl From<FG_SPEED_FDBK> for canopen_std_types::Value {
    fn from(value: FG_SPEED_FDBK) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for FG_SPEED_FDBK {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => FG_SPEED_FDBK);
impl_from!(FG_SPEED_FDBK => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => FG_SPEED_FDBK;
    Error = canopen_std_types::Error);

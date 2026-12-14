use serde::{Deserialize, Serialize};
use strum::FromRepr;

use crate::{impl_from, impl_try_from};

use super::Error;

/// CSA Gain Register
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, Deserialize, Default, FromRepr, PartialEq, Serialize)]
#[repr(u16)]
pub enum CSA_GAIN_FEEDBACK {
    #[default]
    _40V = 0,
    _20V = 1,
    _10V = 2,
    _5V = 3,
    Unknown,
}

impl CSA_GAIN_FEEDBACK {
    /// Offset address
    pub const ADDRESS: u16 = 0x450;

    /// Length in bytes
    pub const LENGTH: usize = 2;

    /// Register name
    pub const NAME: &str = "CSA_GAIN_FEEDBACK";

    /// Decode raw data from LSB bytes
    pub fn from_le_bytes(raw: &[u8]) -> Result<Self, Error> {
        let Ok(raw) = raw.try_into() else {
            return Err(Error::InvalidLengthForDecode {
                register: Self::NAME,
                current_length: raw.len(),
                expected_length: Self::LENGTH,
            });
        };

        let gain_raw = u16::from_le_bytes(raw);

        Ok(gain_raw.into())
    }
}

impl From<CSA_GAIN_FEEDBACK> for u16 {
    fn from(value: CSA_GAIN_FEEDBACK) -> Self {
        value as u16
    }
}

impl From<u16> for CSA_GAIN_FEEDBACK {
    fn from(value: u16) -> Self {
        Self::from_repr(value).unwrap_or(Self::Unknown)
    }
}

impl From<CSA_GAIN_FEEDBACK> for canopen_std_types::Value {
    fn from(value: CSA_GAIN_FEEDBACK) -> Self {
        canopen_std_types::Value::Unsigned16(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for CSA_GAIN_FEEDBACK {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned16()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u16 => CSA_GAIN_FEEDBACK);
impl_from!(CSA_GAIN_FEEDBACK => u16, canopen_std_types::Value);
impl_try_from!(canopen_std_types::Value => CSA_GAIN_FEEDBACK;
    Error = canopen_std_types::Error);

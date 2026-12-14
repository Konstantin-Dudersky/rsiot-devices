use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use super::Error;

/// Register to configure reference profile 1
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct REF_PROFILES1 {
    /// Configuration for Reference profiles
    pub REF_PROFILE_CONFIG: u8,

    /// Duty_ON1 Configuration
    pub DUTY_ON1: u8,

    /// Duty_OFF1 Configuration
    pub DUTY_OFF1: u8,

    /// Duty_CLAMP1 Configuration
    pub DUTY_CLAMP1: u8,

    /// 5 MSB bits for Duty Cycle A
    pub DUTY_A: u8,
}

impl REF_PROFILES1 {
    /// Offset address
    pub const ADDRESS: u16 = 0x94;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "REF_PROFILES1";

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
}

impl From<u32> for REF_PROFILES1 {
    fn from(value: u32) -> Self {
        Self::from(&value)
    }
}

impl From<&u32> for REF_PROFILES1 {
    fn from(value: &u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            REF_PROFILE_CONFIG: bits[29..=30].load_le(),
            DUTY_ON1: bits[21..=28].load_le(),
            DUTY_OFF1: bits[13..=20].load_le(),
            DUTY_CLAMP1: bits[5..=12].load_le(),
            DUTY_A: bits[0..=4].load_le(),
        }
    }
}

impl From<REF_PROFILES1> for u32 {
    fn from(value: REF_PROFILES1) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[29..=30].store_le(value.REF_PROFILE_CONFIG);
        bits[21..=28].store_le(value.DUTY_ON1);
        bits[13..=20].store_le(value.DUTY_OFF1);
        bits[5..=12].store_le(value.DUTY_CLAMP1);
        bits[0..=4].store_le(value.DUTY_A);

        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: REF_PROFILES1 = 0x00000000.into();
        let right = REF_PROFILES1 {
            REF_PROFILE_CONFIG: 0,
            DUTY_ON1: 0,
            DUTY_OFF1: 0,
            DUTY_CLAMP1: 0,
            DUTY_A: 0,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = REF_PROFILES1 {
            REF_PROFILE_CONFIG: 0,
            DUTY_ON1: 0,
            DUTY_OFF1: 0,
            DUTY_CLAMP1: 0,
            DUTY_A: 0,
        }
        .into();

        let right = 0x00000000;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

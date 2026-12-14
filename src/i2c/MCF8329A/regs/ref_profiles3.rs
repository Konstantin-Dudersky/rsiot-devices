use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use super::Error;

/// Register to configure reference profile 3
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct REF_PROFILES3 {
    /// 4 LSB bits for Duty Cycle E Configuration
    pub DUTY_E: u8,

    /// Duty_ON2 Configuration
    pub DUTY_ON2: u8,

    /// Duty_OFF2 Configuration
    pub DUTY_OFF2: u8,

    /// Duty_CLAMP2 Configuration
    pub DUTY_CLAMP2: u8,

    /// Duty hysteresis
    pub DUTY_HYS: u8,
}

impl REF_PROFILES3 {
    /// Offset address
    pub const ADDRESS: u16 = 0x98;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "REF_PROFILES3";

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

impl From<u32> for REF_PROFILES3 {
    fn from(value: u32) -> Self {
        Self::from(&value)
    }
}

impl From<&u32> for REF_PROFILES3 {
    fn from(value: &u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            DUTY_E: bits[27..=30].load_le(),
            DUTY_ON2: bits[19..=26].load_le(),
            DUTY_OFF2: bits[11..=18].load_le(),
            DUTY_CLAMP2: bits[3..=10].load_le(),
            DUTY_HYS: bits[1..=2].load_le(),
        }
    }
}

impl From<REF_PROFILES3> for u32 {
    fn from(value: REF_PROFILES3) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[27..=30].store_le(value.DUTY_E);
        bits[19..=26].store_le(value.DUTY_ON2);
        bits[11..=18].store_le(value.DUTY_OFF2);
        bits[3..=10].store_le(value.DUTY_CLAMP2);
        bits[1..=2].store_le(value.DUTY_HYS);

        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: REF_PROFILES3 = 0x00000004.into();
        let right = REF_PROFILES3 {
            DUTY_E: 0,
            DUTY_ON2: 0,
            DUTY_OFF2: 0,
            DUTY_CLAMP2: 0,
            DUTY_HYS: 2,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = REF_PROFILES3 {
            DUTY_E: 0,
            DUTY_ON2: 0,
            DUTY_OFF2: 0,
            DUTY_CLAMP2: 0,
            DUTY_HYS: 2,
        }
        .into();

        let right = 0x00000004;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use super::Error;

/// Register to configure reference profile 2
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct REF_PROFILES2 {
    /// 3 LSB bits for Duty Cycle A Configuration
    pub DUTY_A: u8,

    /// Duty_B Configuration
    pub DUTY_B: u8,

    /// Duty_C Configuration
    pub DUTY_C: u8,

    /// Duty_D Configuration
    pub DUTY_D: u8,

    /// 4 MSB bits for Duty Cycle E
    pub DUTY_E: u8,
}

impl REF_PROFILES2 {
    /// Offset address
    pub const ADDRESS: u16 = 0x96;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "REF_PROFILES2";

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

impl From<u32> for REF_PROFILES2 {
    fn from(value: u32) -> Self {
        Self::from(&value)
    }
}

impl From<&u32> for REF_PROFILES2 {
    fn from(value: &u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            DUTY_A: bits[28..=30].load_le(),
            DUTY_B: bits[20..=27].load_le(),
            DUTY_C: bits[12..=19].load_le(),
            DUTY_D: bits[4..=11].load_le(),
            DUTY_E: bits[0..=3].load_le(),
        }
    }
}

impl From<REF_PROFILES2> for u32 {
    fn from(value: REF_PROFILES2) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[28..=30].store_le(value.DUTY_A);
        bits[20..=27].store_le(value.DUTY_B);
        bits[12..=19].store_le(value.DUTY_C);
        bits[4..=11].store_le(value.DUTY_D);
        bits[0..=3].store_le(value.DUTY_E);

        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: REF_PROFILES2 = 0x00000000.into();
        let right = REF_PROFILES2 {
            DUTY_A: 0,
            DUTY_B: 0,
            DUTY_C: 0,
            DUTY_D: 0,
            DUTY_E: 0,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = REF_PROFILES2 {
            DUTY_A: 0,
            DUTY_B: 0,
            DUTY_C: 0,
            DUTY_D: 0,
            DUTY_E: 0,
        }
        .into();

        let right = 0x00000000;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

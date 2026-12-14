use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use super::Error;

/// Register to configure reference profile 5
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct REF_PROFILES5 {
    /// 1 LSB of REF_B configuration
    pub REF_B: u8,

    /// Ref C configuration
    pub REF_C: u8,

    /// Ref D configuration
    pub REF_D: u8,

    /// Ref E Configuration
    pub REF_E: u8,
}

impl REF_PROFILES5 {
    /// Offset address
    pub const ADDRESS: u16 = 0x9C;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "REF_PROFILES5";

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

impl From<u32> for REF_PROFILES5 {
    fn from(value: u32) -> Self {
        Self::from(&value)
    }
}

impl From<&u32> for REF_PROFILES5 {
    fn from(value: &u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            REF_B: bits[30..=30].load_le(),
            REF_C: bits[22..=29].load_le(),
            REF_D: bits[14..=21].load_le(),
            REF_E: bits[6..=13].load_le(),
        }
    }
}

impl From<REF_PROFILES5> for u32 {
    fn from(value: REF_PROFILES5) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[30..=30].store_le(value.REF_B);
        bits[22..=29].store_le(value.REF_C);
        bits[14..=21].store_le(value.REF_D);
        bits[6..=13].store_le(value.REF_E);

        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: REF_PROFILES5 = 0x00000000.into();
        let right = REF_PROFILES5 {
            REF_B: 0,
            REF_C: 0,
            REF_D: 0,
            REF_E: 0,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = REF_PROFILES5 {
            REF_B: 0,
            REF_C: 0,
            REF_D: 0,
            REF_E: 0,
        }
        .into();

        let right = 0x00000000;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

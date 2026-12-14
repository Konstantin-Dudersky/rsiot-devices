use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use super::Error;

/// Register to configure reference profile 6
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct REF_PROFILES6 {
    /// Turn off Ref Configuration
    pub REF_OFF2: u8,

    /// Clamp Ref Configuration
    pub REF_CLAMP2: u8,
}

impl REF_PROFILES6 {
    /// Offset address
    pub const ADDRESS: u16 = 0x9E;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "REF_PROFILES6";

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

impl From<u32> for REF_PROFILES6 {
    fn from(value: u32) -> Self {
        Self::from(&value)
    }
}

impl From<&u32> for REF_PROFILES6 {
    fn from(value: &u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            REF_OFF2: bits[23..=30].load_le(),
            REF_CLAMP2: bits[15..=22].load_le(),
        }
    }
}

impl From<REF_PROFILES6> for u32 {
    fn from(value: REF_PROFILES6) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[23..=30].store_le(value.REF_OFF2);
        bits[15..=22].store_le(value.REF_CLAMP2);

        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: REF_PROFILES6 = 0x00000000.into();
        let right = REF_PROFILES6 {
            REF_OFF2: 0,
            REF_CLAMP2: 0,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = REF_PROFILES6 {
            REF_OFF2: 0,
            REF_CLAMP2: 0,
        }
        .into();

        let right = 0x00000000;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

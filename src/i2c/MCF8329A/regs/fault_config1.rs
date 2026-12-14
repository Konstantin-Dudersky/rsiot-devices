use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::Error;

/// Register to configure fault settings 1
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct FAULT_CONFIG1 {
    /// Phase Current Peak Limit (% of BASE_CURRENT)
    pub ILIMIT: u8,

    /// Comparator based lock detection current limit (% of BASE_CURRENT)
    pub HW_LOCK_ILIMIT: u8,

    /// ADC based lock detection current threshold (% of BASE_CURRENT)
    pub LOCK_ILIMIT: u8,

    /// Lock current Limit Mode
    pub LOCK_ILIMIT_MODE: u8,

    /// Lock detection current limit deglitch time
    pub LOCK_ILIMIT_DEG: u8,

    /// Lock detection retry time
    pub LCK_RETRY: u8,

    /// Motor Lock Mode
    pub MTR_LCK_MODE: u8,

    /// IPD timeout fault Enable
    pub IPD_TIMEOUT_FAULT_EN: bool,

    /// IPD frequency fault Enable
    pub IPD_FREQ_FAULT_EN: bool,

    /// Enable indication of current loop and speed loop saturation
    pub SATURATION_FLAGS_EN: bool,
}

impl FAULT_CONFIG1 {
    /// Offset address
    pub const ADDRESS: u16 = 0x90;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "FAULT_CONFIG1";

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

    /// Encode data to LSB bytes
    pub fn to_le_bytes(self) -> [u8; 4] {
        let mut bytes = [0u8; 4];
        let raw: u32 = self.into();
        bytes[0..=3].copy_from_slice(&raw.to_le_bytes());
        bytes
    }
}

impl From<FAULT_CONFIG1> for u32 {
    fn from(value: FAULT_CONFIG1) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[27..=30].store_le(value.ILIMIT);
        bits[23..=26].store_le(value.HW_LOCK_ILIMIT);
        bits[19..=22].store_le(value.LOCK_ILIMIT);
        bits[15..=18].store_le(value.LOCK_ILIMIT_MODE);
        bits[11..=14].store_le(value.LOCK_ILIMIT_DEG);
        bits[7..=10].store_le(value.LCK_RETRY);
        bits[3..=6].store_le(value.MTR_LCK_MODE);
        bits.set(2, value.IPD_TIMEOUT_FAULT_EN);
        bits.set(1, value.IPD_FREQ_FAULT_EN);
        bits.set(0, value.SATURATION_FLAGS_EN);

        raw
    }
}

impl From<u32> for FAULT_CONFIG1 {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            ILIMIT: bits[27..=30].load_le(),
            HW_LOCK_ILIMIT: bits[23..=26].load_le(),
            LOCK_ILIMIT: bits[19..=22].load_le(),
            LOCK_ILIMIT_MODE: bits[15..=18].load_le(),
            LOCK_ILIMIT_DEG: bits[11..=14].load_le(),
            LCK_RETRY: bits[7..=10].load_le(),
            MTR_LCK_MODE: bits[3..=6].load_le(),
            IPD_TIMEOUT_FAULT_EN: bits[2],
            IPD_FREQ_FAULT_EN: bits[1],
            SATURATION_FLAGS_EN: bits[0],
        }
    }
}

impl From<FAULT_CONFIG1> for canopen_std_types::Value {
    fn from(value: FAULT_CONFIG1) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for FAULT_CONFIG1 {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => FAULT_CONFIG1);
impl_from!(FAULT_CONFIG1 => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => FAULT_CONFIG1;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: FAULT_CONFIG1 = 0x465A31A6.into();
        let right = FAULT_CONFIG1 {
            ILIMIT: 8,
            HW_LOCK_ILIMIT: 12,
            LOCK_ILIMIT: 11,
            LOCK_ILIMIT_MODE: 4,
            LOCK_ILIMIT_DEG: 6,
            LCK_RETRY: 3,
            MTR_LCK_MODE: 4,
            IPD_TIMEOUT_FAULT_EN: true,
            IPD_FREQ_FAULT_EN: true,
            SATURATION_FLAGS_EN: false,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = FAULT_CONFIG1 {
            ILIMIT: 8,
            HW_LOCK_ILIMIT: 12,
            LOCK_ILIMIT: 11,
            LOCK_ILIMIT_MODE: 4,
            LOCK_ILIMIT_DEG: 6,
            LCK_RETRY: 3,
            MTR_LCK_MODE: 4,
            IPD_TIMEOUT_FAULT_EN: true,
            IPD_FREQ_FAULT_EN: true,
            SATURATION_FLAGS_EN: false,
        }
        .into();

        let right = 0x465A31A6;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

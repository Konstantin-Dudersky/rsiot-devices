use serde::{Deserialize, Serialize};

use super::Error;

/// Supply voltage register
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct PHASE_CURRENT_A {
    /// value indicating measured current on Phase A
    pub current: f32,
}

impl PHASE_CURRENT_A {
    /// Offset address
    pub const ADDRESS: u16 = 0x43C;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "PHASE_CURRENT_A";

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

        let current = raw as f32;

        Ok(Self { current })
    }
}

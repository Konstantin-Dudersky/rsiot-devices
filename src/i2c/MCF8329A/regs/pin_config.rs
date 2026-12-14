use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use super::Error;

/// Register to configure hardware pins
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct PIN_CONFIG {
    /// Max value of Flux Weakening Current Reference as % of ILIMIT
    pub FLUX_WEAKENING_CURRENT_RATIO: u8,

    /// Vdc filter disable
    pub VdcFilterDisable: bool,

    /// Lead Angle (deg)
    pub LEAD_ANGLE: u8,

    /// Maximum power (Watts)
    pub MAX_POWER: u16,

    /// FG Configuration During Stop
    pub FG_IDLE_CONFIG: u8,

    /// FG signal behavior during faul
    pub FG_FAULT_CONFIG: u8,

    /// Brake Pin Mode
    pub BRAKE_PIN_MODE: bool,

    /// Brake pin override
    pub BRAKE_INPUT: u8,

    /// Configure Reference Command mode from Speed pin
    pub SPEED_MODE: u8,
}

impl PIN_CONFIG {
    /// Offset address
    pub const ADDRESS: u16 = 0xA4;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "PIN_CONFIG";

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

impl Default for PIN_CONFIG {
    fn default() -> Self {
        Self {
            FLUX_WEAKENING_CURRENT_RATIO: 4,
            VdcFilterDisable: false,
            LEAD_ANGLE: 0,
            MAX_POWER: 100,
            FG_IDLE_CONFIG: 1,
            FG_FAULT_CONFIG: 2,
            BRAKE_PIN_MODE: false,
            BRAKE_INPUT: 2,
            SPEED_MODE: 1,
        }
    }
}

impl From<u32> for PIN_CONFIG {
    fn from(value: u32) -> Self {
        Self::from(&value)
    }
}

impl From<&u32> for PIN_CONFIG {
    fn from(value: &u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            FLUX_WEAKENING_CURRENT_RATIO: bits[28..=30].load_le(),
            VdcFilterDisable: bits[27],
            LEAD_ANGLE: bits[22..=26].load_le(),
            MAX_POWER: bits[11..=21].load_le(),
            FG_IDLE_CONFIG: bits[9..=10].load_le(),
            FG_FAULT_CONFIG: bits[7..=8].load_le(),
            BRAKE_PIN_MODE: bits[5],
            BRAKE_INPUT: bits[2..=3].load_le(),
            SPEED_MODE: bits[0..=1].load_le(),
        }
    }
}

impl From<PIN_CONFIG> for u32 {
    fn from(value: PIN_CONFIG) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[28..=30].store_le(value.FLUX_WEAKENING_CURRENT_RATIO);
        bits.set(27, value.VdcFilterDisable);
        bits[22..=26].store_le(value.LEAD_ANGLE);
        bits[11..=21].store_le(value.MAX_POWER);
        bits[9..=10].store_le(value.FG_IDLE_CONFIG);
        bits[7..=8].store_le(value.FG_FAULT_CONFIG);
        bits.set(5, value.BRAKE_PIN_MODE);
        bits[2..=3].store_le(value.BRAKE_INPUT);
        bits[0..=1].store_le(value.SPEED_MODE);

        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: PIN_CONFIG = 0x40032309.into();
        let right = PIN_CONFIG {
            FLUX_WEAKENING_CURRENT_RATIO: 4,
            VdcFilterDisable: false,
            LEAD_ANGLE: 0,
            MAX_POWER: 100,
            FG_IDLE_CONFIG: 1,
            FG_FAULT_CONFIG: 2,
            BRAKE_PIN_MODE: false,
            BRAKE_INPUT: 2,
            SPEED_MODE: 1,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = PIN_CONFIG {
            FLUX_WEAKENING_CURRENT_RATIO: 4,
            VdcFilterDisable: false,
            LEAD_ANGLE: 0,
            MAX_POWER: 100,
            FG_IDLE_CONFIG: 1,
            FG_FAULT_CONFIG: 2,
            BRAKE_PIN_MODE: false,
            BRAKE_INPUT: 2,
            SPEED_MODE: 1,
        }
        .into();

        let right = 0x40032309;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

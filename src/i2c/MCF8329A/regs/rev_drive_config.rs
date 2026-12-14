use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use super::Error;

/// Register to configure reverse drive settings
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct REV_DRIVE_CONFIG {
    /// Open loop acceleration coefficient A1 during reverse drive
    pub rev_drv_open_loop_accel_a1: u8,

    /// Open loop acceleration coefficient A2 during reverse drive
    pub rev_drv_open_loop_accel_a2: u8,

    /// Bus current limit during active braking (% of BASE_CURRENT)
    pub active_brake_current_limit: u8,

    /// 10-bit value for active braking PI loop Kp.
    pub active_brake_kp: u16,

    /// 10-bit value for active braking PI loop Ki.
    pub active_brake_ki: u16,
}

impl REV_DRIVE_CONFIG {
    /// Offset address
    pub const ADDRESS: u16 = 0x82;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "REV_DRIVE_CONFIG";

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

impl From<u32> for REV_DRIVE_CONFIG {
    fn from(value: u32) -> Self {
        Self::from(&value)
    }
}

impl From<&u32> for REV_DRIVE_CONFIG {
    fn from(value: &u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            rev_drv_open_loop_accel_a1: bits[27..=30].load_le(),
            rev_drv_open_loop_accel_a2: bits[23..=26].load_le(),
            active_brake_current_limit: bits[20..=22].load_le(),
            active_brake_kp: bits[10..=19].load_le(),
            active_brake_ki: bits[0..=9].load_le(),
        }
    }
}

impl From<REV_DRIVE_CONFIG> for u32 {
    fn from(value: REV_DRIVE_CONFIG) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[27..=30].store_le(value.rev_drv_open_loop_accel_a1);
        bits[23..=26].store_le(value.rev_drv_open_loop_accel_a2);
        bits[20..=22].store_le(value.active_brake_current_limit);
        bits[10..=19].store_le(value.active_brake_kp);
        bits[0..=9].store_le(value.active_brake_ki);

        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: REV_DRIVE_CONFIG = 0x48300000.into();
        let right = REV_DRIVE_CONFIG {
            rev_drv_open_loop_accel_a1: 9,
            rev_drv_open_loop_accel_a2: 0,
            active_brake_current_limit: 3,
            active_brake_kp: 0,
            active_brake_ki: 0,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = REV_DRIVE_CONFIG {
            rev_drv_open_loop_accel_a1: 9,
            rev_drv_open_loop_accel_a2: 0,
            active_brake_current_limit: 3,
            active_brake_kp: 0,
            active_brake_ki: 0,
        }
        .into();

        let right = 0x48300000;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use super::Error;

/// Register to configure motor startup settings 2
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct MOTOR_STARTUP2 {
    /// Open Loop current limit (% of BASE_CURRENT)
    pub OL_ILIMIT: u8,

    /// Open loop acceleration coefficient A1
    pub OL_ACC_A1: u8,

    /// Open loop acceleration coefficient A2
    pub OL_ACC_A2: u8,

    /// Auto Handoff Enable
    pub AUTO_HANDOFF_EN: bool,

    /// Open to Close loop Handoff Threshold (% of MAX_SPEED)
    pub OPN_CL_HANDOFF_THR: u8,

    /// Align Angle
    pub ALIGN_ANGLE: u8,

    /// Frequency of first cycle in slow first cycle startup (% of MAX_SPEED)
    pub SLOW_FIRST_CYC_FREQ: u8,

    /// First cycle frequency in open loop for align, double align and IPD startup options
    pub FIRST_CYCLE_FREQ_SEL: bool,

    /// Ramp rate for reducing difference between estimated angle and open loop angle
    pub THETA_ERROR_RAMP_RATE: u8,
}

impl MOTOR_STARTUP2 {
    /// Offset address
    pub const ADDRESS: u16 = 0x86;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "MOTOR_STARTUP2";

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

impl From<u32> for MOTOR_STARTUP2 {
    fn from(value: u32) -> Self {
        Self::from(&value)
    }
}

impl From<&u32> for MOTOR_STARTUP2 {
    fn from(value: &u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            OL_ILIMIT: bits[27..=30].load_le(),
            OL_ACC_A1: bits[23..=26].load_le(),
            OL_ACC_A2: bits[19..=22].load_le(),
            AUTO_HANDOFF_EN: bits[18],
            OPN_CL_HANDOFF_THR: bits[13..=17].load_le(),
            ALIGN_ANGLE: bits[8..=12].load_le(),
            SLOW_FIRST_CYC_FREQ: bits[4..=7].load_le(),
            FIRST_CYCLE_FREQ_SEL: bits[3],
            THETA_ERROR_RAMP_RATE: bits[0..=2].load_le(),
        }
    }
}

impl From<MOTOR_STARTUP2> for u32 {
    fn from(value: MOTOR_STARTUP2) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[27..=30].store_le(value.OL_ILIMIT);
        bits[23..=26].store_le(value.OL_ACC_A1);
        bits[19..=22].store_le(value.OL_ACC_A2);
        bits.set(18, value.AUTO_HANDOFF_EN);
        bits[13..=17].store_le(value.OPN_CL_HANDOFF_THR);
        bits[8..=12].store_le(value.ALIGN_ANGLE);
        bits[4..=7].store_le(value.SLOW_FIRST_CYC_FREQ);
        bits.set(3, value.FIRST_CYCLE_FREQ_SEL);
        bits[0..=2].store_le(value.THETA_ERROR_RAMP_RATE);
        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: MOTOR_STARTUP2 = 0x2D81C007.into();
        let right = MOTOR_STARTUP2 {
            OL_ILIMIT: 5,
            OL_ACC_A1: 11,
            OL_ACC_A2: 0,
            AUTO_HANDOFF_EN: false,
            OPN_CL_HANDOFF_THR: 14,
            ALIGN_ANGLE: 0,
            SLOW_FIRST_CYC_FREQ: 0,
            FIRST_CYCLE_FREQ_SEL: false,
            THETA_ERROR_RAMP_RATE: 7,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = MOTOR_STARTUP2 {
            OL_ILIMIT: 5,
            OL_ACC_A1: 11,
            OL_ACC_A2: 0,
            AUTO_HANDOFF_EN: false,
            OPN_CL_HANDOFF_THR: 14,
            ALIGN_ANGLE: 0,
            SLOW_FIRST_CYC_FREQ: 0,
            FIRST_CYCLE_FREQ_SEL: false,
            THETA_ERROR_RAMP_RATE: 7,
        }
        .into();

        let right = 0x2D81C007;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

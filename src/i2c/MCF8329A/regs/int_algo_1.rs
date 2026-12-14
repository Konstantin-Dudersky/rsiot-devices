use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use super::Error;

/// Register to configure internal algorithm parameters 1
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct INT_ALGO_1 {
    /// Speed Reference difference (% of MAX_SPEED) to come out of Active Brake state
    pub ACTIVE_BRAKE_SPEED_DELTA_LIMIT_EXIT: u8,

    /// Glitch filter applied on SPEED/WAKE pin in PWM and Frequency input mode
    pub SPEED_PIN_GLITCH_FILTER: u8,

    /// Enable fast speed detection during ISD
    pub FAST_ISD_EN: bool,

    /// Persistence time for declaring motor has stopped
    pub ISD_STOP_TIME: u8,

    /// Persistence time for declaring motor is running
    pub ISD_RUN_TIME: u8,

    /// Timeout in case ISD is unable to reliably detect speed or direction
    pub ISD_TIMEOUT: u8,

    /// Minimum BEMF for auto handoff
    pub AUTO_HANDOFF_MIN_BEMF: u8,

    /// Open Loop Current Reference for MPET (% of BASE_CURRENT)
    pub MPET_OPEN_LOOP_CURR_REF: u8,

    /// Open Loop Speed Reference for MPET (% of MAXIMUM_SPEED)
    pub MPET_OPEN_LOOP_SPEED_REF: u8,

    /// Open loop acceleration for MPET
    pub MPET_OPEN_LOOP_SLEW_RATE: u8,

    /// % of open loop acceleration to be applied during open loop deceleration in reverse drive
    pub REV_DRV_OPEN_LOOP_DEC: u8,
}

impl INT_ALGO_1 {
    /// Offset address
    pub const ADDRESS: u16 = 0xA0;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "INT_ALGO_1";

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

impl From<u32> for INT_ALGO_1 {
    fn from(value: u32) -> Self {
        Self::from(&value)
    }
}

impl From<&u32> for INT_ALGO_1 {
    fn from(value: &u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            ACTIVE_BRAKE_SPEED_DELTA_LIMIT_EXIT: bits[29..=30].load_le(),
            SPEED_PIN_GLITCH_FILTER: bits[27..=28].load_le(),
            FAST_ISD_EN: bits[26],
            ISD_STOP_TIME: bits[24..=25].load_le(),
            ISD_RUN_TIME: bits[22..=23].load_le(),
            ISD_TIMEOUT: bits[20..=21].load_le(),
            AUTO_HANDOFF_MIN_BEMF: bits[17..=19].load_le(),
            MPET_OPEN_LOOP_CURR_REF: bits[8..=10].load_le(),
            MPET_OPEN_LOOP_SPEED_REF: bits[6..=7].load_le(),
            MPET_OPEN_LOOP_SLEW_RATE: bits[3..=5].load_le(),
            REV_DRV_OPEN_LOOP_DEC: bits[0..=2].load_le(),
        }
    }
}

impl From<INT_ALGO_1> for u32 {
    fn from(value: INT_ALGO_1) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[29..=30].store_le(value.ACTIVE_BRAKE_SPEED_DELTA_LIMIT_EXIT);
        bits[27..=28].store_le(value.SPEED_PIN_GLITCH_FILTER);
        bits.set(26, value.FAST_ISD_EN);
        bits[24..=25].store_le(value.ISD_STOP_TIME);
        bits[22..=23].store_le(value.ISD_RUN_TIME);
        bits[20..=21].store_le(value.ISD_TIMEOUT);
        bits[17..=19].store_le(value.AUTO_HANDOFF_MIN_BEMF);
        bits[8..=10].store_le(value.MPET_OPEN_LOOP_CURR_REF);
        bits[6..=7].store_le(value.MPET_OPEN_LOOP_SPEED_REF);
        bits[3..=5].store_le(value.MPET_OPEN_LOOP_SLEW_RATE);
        bits[0..=2].store_le(value.REV_DRV_OPEN_LOOP_DEC);

        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: INT_ALGO_1 = 0x0946027D.into();
        let right = INT_ALGO_1 {
            ACTIVE_BRAKE_SPEED_DELTA_LIMIT_EXIT: 0,
            SPEED_PIN_GLITCH_FILTER: 1,
            FAST_ISD_EN: false,
            ISD_STOP_TIME: 1,
            ISD_RUN_TIME: 1,
            ISD_TIMEOUT: 0,
            AUTO_HANDOFF_MIN_BEMF: 3,
            MPET_OPEN_LOOP_CURR_REF: 2,
            MPET_OPEN_LOOP_SPEED_REF: 1,
            MPET_OPEN_LOOP_SLEW_RATE: 7,
            REV_DRV_OPEN_LOOP_DEC: 5,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = INT_ALGO_1 {
            ACTIVE_BRAKE_SPEED_DELTA_LIMIT_EXIT: 0,
            SPEED_PIN_GLITCH_FILTER: 1,
            FAST_ISD_EN: false,
            ISD_STOP_TIME: 1,
            ISD_RUN_TIME: 1,
            ISD_TIMEOUT: 0,
            AUTO_HANDOFF_MIN_BEMF: 3,
            MPET_OPEN_LOOP_CURR_REF: 2,
            MPET_OPEN_LOOP_SPEED_REF: 1,
            MPET_OPEN_LOOP_SLEW_RATE: 7,
            REV_DRV_OPEN_LOOP_DEC: 5,
        }
        .into();

        let right = 0x0946027D;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

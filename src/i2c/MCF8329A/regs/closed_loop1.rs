use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::Error;

/// Register to configure close loop settings 1
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct CLOSED_LOOP1 {
    /// Closed loop acceleration
    pub CL_ACC: u8,

    /// Closed loop deceleration configuration
    pub CL_DEC_CONFIG: bool,

    /// Closed loop deceleration
    pub CL_DEC: u8,

    /// PWM output frequency
    pub PWM_FREQ_OUT: u8,

    /// FG select
    pub FG_SEL: u8,

    /// FG Division factor
    pub FG_DIV: u8,

    /// FG output configuration
    pub FG_CONFIG: bool,

    /// FG output BEMF threshold, calculated as voltage at SHx pin divided by voltage gain.
    pub FG_BEMF_THR: u8,

    /// AVS enable
    pub AVS_EN: bool,

    /// Deadtime compensation enable
    pub DEADTIME_COMP_EN: bool,

    /// Motor stop option applied when MTR_STOP is recirculation Mode and motor is running in align
    /// or open loop
    pub LOW_SPEED_RECIRC_BRAKE_EN: bool,
}

impl CLOSED_LOOP1 {
    /// Offset address
    pub const ADDRESS: u16 = 0x88;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "CLOSED_LOOP1";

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

impl Default for CLOSED_LOOP1 {
    fn default() -> Self {
        Self {
            CL_ACC: 14,
            CL_DEC_CONFIG: true,
            CL_DEC: 14,
            PWM_FREQ_OUT: 3,
            FG_SEL: 0,
            FG_DIV: 1,
            FG_CONFIG: true,
            FG_BEMF_THR: 3,
            AVS_EN: true,
            DEADTIME_COMP_EN: false,
            LOW_SPEED_RECIRC_BRAKE_EN: false,
        }
    }
}

impl From<CLOSED_LOOP1> for u32 {
    fn from(value: CLOSED_LOOP1) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[25..=29].store_le(value.CL_ACC);
        bits.set(24, value.CL_DEC_CONFIG);
        bits[19..=23].store_le(value.CL_DEC);
        bits[15..=18].store_le(value.PWM_FREQ_OUT);
        bits[12..=13].store_le(value.FG_SEL);
        bits[8..=11].store_le(value.FG_DIV);
        bits.set(7, value.FG_CONFIG);
        bits[4..=6].store_le(value.FG_BEMF_THR);
        bits.set(3, value.AVS_EN);
        bits.set(1, value.DEADTIME_COMP_EN);
        bits.set(0, value.LOW_SPEED_RECIRC_BRAKE_EN);

        raw
    }
}

impl From<u32> for CLOSED_LOOP1 {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            CL_ACC: bits[25..=29].load_le(),
            CL_DEC_CONFIG: bits[24],
            CL_DEC: bits[19..=23].load_le(),
            PWM_FREQ_OUT: bits[15..=18].load_le(),
            FG_SEL: bits[12..=13].load_le(),
            FG_DIV: bits[8..=11].load_le(),
            FG_CONFIG: bits[7],
            FG_BEMF_THR: bits[4..=6].load_le(),
            AVS_EN: bits[3],
            DEADTIME_COMP_EN: bits[1],
            LOW_SPEED_RECIRC_BRAKE_EN: bits[0],
        }
    }
}

impl From<CLOSED_LOOP1> for canopen_std_types::Value {
    fn from(value: CLOSED_LOOP1) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for CLOSED_LOOP1 {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => CLOSED_LOOP1);
impl_from!(CLOSED_LOOP1 => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => CLOSED_LOOP1;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: CLOSED_LOOP1 = 0x1D7181B8.into();
        let right = CLOSED_LOOP1 {
            CL_ACC: 14,
            CL_DEC_CONFIG: true,
            CL_DEC: 14,
            PWM_FREQ_OUT: 3,
            FG_SEL: 0,
            FG_DIV: 1,
            FG_CONFIG: true,
            FG_BEMF_THR: 3,
            AVS_EN: true,
            DEADTIME_COMP_EN: false,
            LOW_SPEED_RECIRC_BRAKE_EN: false,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = CLOSED_LOOP1 {
            CL_ACC: 14,
            CL_DEC_CONFIG: true,
            CL_DEC: 14,
            PWM_FREQ_OUT: 3,
            FG_SEL: 0,
            FG_DIV: 1,
            FG_CONFIG: true,
            FG_BEMF_THR: 3,
            AVS_EN: true,
            DEADTIME_COMP_EN: false,
            LOW_SPEED_RECIRC_BRAKE_EN: false,
        }
        .into();

        let right = 0x1D7181B8;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use super::Error;

/// Register to configure motor startup settings 1
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct MOTOR_STARTUP1 {
    /// Motor startup option
    pub mtr_startup: u8,

    /// Align, slow first cycle and open loop current ramp rate
    pub align_slow_ramp_rate: u8,

    /// Align time
    pub align_time: u8,

    /// Align or slow first cycle current limit (% of BASE_CURRENT)
    pub align_or_slow_current_limit: u8,

    /// IPD Clock Frequency
    pub ipd_clk_freq: u8,

    /// IPD Current Threshold (% of BASE_CURRENT)
    pub ipd_curr_thr: u8,

    /// IPD advance angle
    pub ipd_adv_angle: u8,

    /// Number of times IPD is executed
    pub ipd_repeat: u8,

    /// Open loop current limit configuration
    pub ol_ilimit_config: bool,

    /// Iq ramp down for transition from open loop to closed loop
    pub iq_ramp_down_en: bool,

    /// Enable active braking during deceleration
    pub active_brake_en: bool,

    /// Open loop Configuration setting for reverse drive
    pub rev_drv_config: bool,
}

impl MOTOR_STARTUP1 {
    /// Offset address
    pub const ADDRESS: u16 = 0x84;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "MOTOR_STARTUP1";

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

impl From<u32> for MOTOR_STARTUP1 {
    fn from(value: u32) -> Self {
        Self::from(&value)
    }
}

impl From<&u32> for MOTOR_STARTUP1 {
    fn from(value: &u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            mtr_startup: bits[29..=30].load_le(),
            align_slow_ramp_rate: bits[25..=28].load_le(),
            align_time: bits[21..=24].load_le(),
            align_or_slow_current_limit: bits[17..=20].load_le(),
            ipd_clk_freq: bits[14..=16].load_le(),
            ipd_curr_thr: bits[9..=13].load_le(),
            ipd_adv_angle: bits[6..=7].load_le(),
            ipd_repeat: bits[4..=5].load_le(),
            ol_ilimit_config: bits[3],
            iq_ramp_down_en: bits[2],
            active_brake_en: bits[1],
            rev_drv_config: bits[0],
        }
    }
}

impl From<MOTOR_STARTUP1> for u32 {
    fn from(value: MOTOR_STARTUP1) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[29..=30].store_le(value.mtr_startup);
        bits[25..=28].store_le(value.align_slow_ramp_rate);
        bits[21..=24].store_le(value.align_time);
        bits[17..=20].store_le(value.align_or_slow_current_limit);
        bits[14..=16].store_le(value.ipd_clk_freq);
        bits[9..=13].store_le(value.ipd_curr_thr);
        bits[6..=7].store_le(value.ipd_adv_angle);
        bits[4..=5].store_le(value.ipd_repeat);
        bits.set(3, value.ol_ilimit_config);
        bits.set(2, value.iq_ramp_down_en);
        bits.set(1, value.active_brake_en);
        bits.set(0, value.rev_drv_config);
        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: MOTOR_STARTUP1 = 0x10A64CC0.into();
        let right = MOTOR_STARTUP1 {
            mtr_startup: 0,
            align_slow_ramp_rate: 8,
            align_time: 5,
            align_or_slow_current_limit: 3,
            ipd_clk_freq: 1,
            ipd_curr_thr: 6,
            ipd_adv_angle: 3,
            ipd_repeat: 0,
            ol_ilimit_config: false,
            iq_ramp_down_en: false,
            active_brake_en: false,
            rev_drv_config: false,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = MOTOR_STARTUP1 {
            mtr_startup: 0,
            align_slow_ramp_rate: 8,
            align_time: 5,
            align_or_slow_current_limit: 3,
            ipd_clk_freq: 1,
            ipd_curr_thr: 6,
            ipd_adv_angle: 3,
            ipd_repeat: 0,
            ol_ilimit_config: false,
            iq_ramp_down_en: false,
            active_brake_en: false,
            rev_drv_config: false,
        }
        .into();

        let right = 0x10A64CC0;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

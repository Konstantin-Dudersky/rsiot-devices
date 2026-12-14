use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use super::Error;

/// Register to peripheral 1
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct PERI_CONFIG1 {
    /// Spread Spectrum Modulation Disable
    pub spread_spectrum_modulation_dis: bool,

    /// Dead time
    pub dig_dead_time: u8,

    /// Bus Current Limit (% of BASE_CURRENT)
    pub bus_current_limit: u8,

    /// Bus Current Limit Enable
    pub bus_current_limit_enable: bool,

    /// DIR pin override
    pub dir_input: u8,

    /// Response to change of DIR pin status
    pub dir_change_mode: bool,

    /// Speed Reference difference(% of MAX_SPEED) to enter Active Brake state
    pub active_brake_speed_delta_limit_entry: u8,

    /// Modulation Index limit below which active braking will be applied
    pub active_brake_mod_index_limit: u8,

    /// SPEED/WAKE pin PWM input frequency selection
    pub spd_range_select: bool,

    /// Modulation Index Reference to be tracked in Flux Weakening mode
    pub flux_weakening_reference: u8,

    /// Control mode
    pub CTRL_MODE: u8,

    /// Saliency Percentage calculated as ((Lq-Ld) × 100)/(4 × (Lq+Ld))
    pub SALIENCY_PERCENTAGE: u8,
}

impl PERI_CONFIG1 {
    /// Offset address
    pub const ADDRESS: u16 = 0xAA;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "PERI_CONFIG1";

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

impl From<u32> for PERI_CONFIG1 {
    fn from(value: u32) -> Self {
        Self::from(&value)
    }
}

impl From<&u32> for PERI_CONFIG1 {
    fn from(value: &u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            spread_spectrum_modulation_dis: bits[30],
            dig_dead_time: bits[26..=29].load_le(),
            bus_current_limit: bits[22..=25].load_le(),
            bus_current_limit_enable: bits[21],
            dir_input: bits[19..=20].load_le(),
            dir_change_mode: bits[18],
            active_brake_speed_delta_limit_entry: bits[13..=16].load_le(),
            active_brake_mod_index_limit: bits[10..=12].load_le(),
            spd_range_select: bits[9],
            flux_weakening_reference: bits[6..=7].load_le(),
            CTRL_MODE: bits[4..=5].load_le(),
            SALIENCY_PERCENTAGE: bits[0..=3].load_le(),
        }
    }
}

impl From<PERI_CONFIG1> for u32 {
    fn from(value: PERI_CONFIG1) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits.set(30, value.spread_spectrum_modulation_dis);
        bits[26..=29].store_le(value.dig_dead_time);
        bits[22..=25].store_le(value.bus_current_limit);
        bits.set(21, value.bus_current_limit_enable);
        bits[19..=20].store_le(value.dir_input);
        bits.set(18, value.dir_change_mode);
        bits[13..=16].store_le(value.active_brake_speed_delta_limit_entry);
        bits[10..=12].store_le(value.active_brake_mod_index_limit);
        bits.set(9, value.spd_range_select);
        bits[6..=7].store_le(value.flux_weakening_reference);
        bits[4..=5].store_le(value.CTRL_MODE);
        bits[0..=3].store_le(value.SALIENCY_PERCENTAGE);
        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: PERI_CONFIG1 = 0x69845CC0.into();
        let right = PERI_CONFIG1 {
            spread_spectrum_modulation_dis: true,
            dig_dead_time: 10,
            bus_current_limit: 6,
            bus_current_limit_enable: false,
            dir_input: 0,
            dir_change_mode: true,
            active_brake_speed_delta_limit_entry: 2,
            active_brake_mod_index_limit: 7,
            spd_range_select: false,
            flux_weakening_reference: 3,
            CTRL_MODE: 0,
            SALIENCY_PERCENTAGE: 0,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = PERI_CONFIG1 {
            spread_spectrum_modulation_dis: true,
            dig_dead_time: 10,
            bus_current_limit: 6,
            bus_current_limit_enable: false,
            dir_input: 0,
            dir_change_mode: true,
            active_brake_speed_delta_limit_entry: 2,
            active_brake_mod_index_limit: 7,
            spd_range_select: false,
            flux_weakening_reference: 3,
            CTRL_MODE: 0,
            SALIENCY_PERCENTAGE: 0,
        }
        .into();

        let right = 0x0000807B;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use super::Error;

/// Register to configure internal algorithm parameters 2
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct INT_ALGO_2 {
    /// 10-bit value for flux weakening Kp
    pub FLUX_WEAKENING_KP: u16,

    /// 10-bit value for flux weakening Ki
    pub FLUX_WEAKENING_KI: u16,

    /// Flux Weakening Enable
    pub FLUX_WEAKENING_EN: bool,

    /// Close loop acceleration when estimator is not yet fully aligned just after transition to
    /// closed loop
    pub CL_SLOW_ACC: u8,

    /// Bus Current slew rate during active braking (A/s)
    pub ACTIVE_BRAKE_BUS_CURRENT_SLEW_RATE: u8,

    /// MPET parameters selection
    pub MPET_KE_MEAS_PARAMETER_SELECT: bool,

    /// IPD high resolution enable
    pub IPD_HIGH_RESOLUTION_EN: bool,
}

impl INT_ALGO_2 {
    /// Offset address
    pub const ADDRESS: u16 = 0xA2;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "INT_ALGO_2";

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

impl From<u32> for INT_ALGO_2 {
    fn from(value: u32) -> Self {
        Self::from(&value)
    }
}

impl From<&u32> for INT_ALGO_2 {
    fn from(value: &u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            FLUX_WEAKENING_KP: bits[21..=30].load_le(),
            FLUX_WEAKENING_KI: bits[11..=20].load_le(),
            FLUX_WEAKENING_EN: bits[10],
            CL_SLOW_ACC: bits[6..=9].load_le(),
            ACTIVE_BRAKE_BUS_CURRENT_SLEW_RATE: bits[3..=5].load_le(),
            MPET_KE_MEAS_PARAMETER_SELECT: bits[1],
            IPD_HIGH_RESOLUTION_EN: bits[0],
        }
    }
}

impl From<INT_ALGO_2> for u32 {
    fn from(value: INT_ALGO_2) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[21..=30].store_le(value.FLUX_WEAKENING_KP);
        bits[11..=20].store_le(value.FLUX_WEAKENING_KI);
        bits.set(10, value.FLUX_WEAKENING_EN);
        bits[6..=9].store_le(value.CL_SLOW_ACC);
        bits[3..=5].store_le(value.ACTIVE_BRAKE_BUS_CURRENT_SLEW_RATE);
        bits.set(1, value.MPET_KE_MEAS_PARAMETER_SELECT);
        bits.set(0, value.IPD_HIGH_RESOLUTION_EN);

        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: INT_ALGO_2 = 0x020082E3.into();
        let right = INT_ALGO_2 {
            FLUX_WEAKENING_KP: 16,
            FLUX_WEAKENING_KI: 16,
            FLUX_WEAKENING_EN: false,
            CL_SLOW_ACC: 11,
            ACTIVE_BRAKE_BUS_CURRENT_SLEW_RATE: 4,
            MPET_KE_MEAS_PARAMETER_SELECT: true,
            IPD_HIGH_RESOLUTION_EN: true,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = INT_ALGO_2 {
            FLUX_WEAKENING_KP: 16,
            FLUX_WEAKENING_KI: 16,
            FLUX_WEAKENING_EN: false,
            CL_SLOW_ACC: 11,
            ACTIVE_BRAKE_BUS_CURRENT_SLEW_RATE: 4,
            MPET_KE_MEAS_PARAMETER_SELECT: true,
            IPD_HIGH_RESOLUTION_EN: true,
        }
        .into();

        let right = 0x020082E3;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

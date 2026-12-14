use bitvec::{field::BitField, order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::Error;

/// Register to configure fault settings 2
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct FAULT_CONFIG2 {
    /// Lock 1 (Abnormal Speed) Enable
    pub LOCK1_EN: bool,

    /// Lock 2 (Abnormal BEMF) Enable
    pub LOCK2_EN: bool,

    /// Lock 3 (No Motor) Enable
    pub LOCK3_EN: bool,

    /// Abnormal speed lock threshold (% of MAX_SPEED)
    pub LOCK_ABN_SPEED: u8,

    /// Abnormal BEMF lock threshold (% of expected BEMF) Expected BEMF = MOTOR_BEMF_CONST ×
    /// Estimated Speed
    pub ABNORMAL_BEMF_THR: u8,

    /// No motor lock threshold (% of BASE_CURRENT)
    pub NO_MTR_THR: u8,

    /// Hardware Lock Detection current mode
    pub HW_LOCK_ILIMIT_MODE: u8,

    /// Hardware Lock Detection current limit deglitch time
    pub HW_LOCK_ILIMIT_DEG: u8,

    /// Hysteresis for DC bus under voltage and over voltage auto recovery
    pub VM_UV_OV_HYS: bool,

    /// DC Bus Undervoltage for running motor (V)
    pub MIN_VM_MOTOR: u8,

    /// DC Bus Undervoltage Fault Recovery Mode
    pub MIN_VM_MODE: bool,

    /// DC Bus Overvoltage for running motor
    pub MAX_VM_MOTOR: u8,

    /// DC Bus Overvoltage Fault Recovery Mode
    pub MAX_VM_MODE: bool,

    /// Automatic retry attempts. This is used only if any of the fault mode is configured as
    /// "retry"
    pub AUTO_RETRY_TIMES: u8,
}

impl FAULT_CONFIG2 {
    /// Offset address
    pub const ADDRESS: u16 = 0x92;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "FAULT_CONFIG2";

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

impl Default for FAULT_CONFIG2 {
    fn default() -> Self {
        Self {
            LOCK1_EN: true,
            LOCK2_EN: true,
            LOCK3_EN: true,
            LOCK_ABN_SPEED: 0,
            ABNORMAL_BEMF_THR: 5,
            NO_MTR_THR: 0,
            HW_LOCK_ILIMIT_MODE: 4,
            HW_LOCK_ILIMIT_DEG: 2,
            VM_UV_OV_HYS: true,
            MIN_VM_MOTOR: 0,
            MIN_VM_MODE: true,
            MAX_VM_MOTOR: 0,
            MAX_VM_MODE: true,
            AUTO_RETRY_TIMES: 0,
        }
    }
}

impl From<FAULT_CONFIG2> for u32 {
    fn from(value: FAULT_CONFIG2) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits.set(30, value.LOCK1_EN);
        bits.set(29, value.LOCK2_EN);
        bits.set(28, value.LOCK3_EN);
        bits[25..=27].store_le(value.LOCK_ABN_SPEED);
        bits[22..=24].store_le(value.ABNORMAL_BEMF_THR);
        bits[19..=21].store_le(value.NO_MTR_THR);
        bits[15..=18].store_le(value.HW_LOCK_ILIMIT_MODE);
        bits[12..=14].store_le(value.HW_LOCK_ILIMIT_DEG);
        bits.set(11, value.VM_UV_OV_HYS);
        bits[8..=10].store_le(value.MIN_VM_MOTOR);
        bits.set(7, value.MIN_VM_MODE);
        bits[4..=6].store_le(value.MAX_VM_MOTOR);
        bits.set(3, value.MAX_VM_MODE);
        bits[0..=2].store_le(value.AUTO_RETRY_TIMES);

        raw
    }
}

impl From<u32> for FAULT_CONFIG2 {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            LOCK1_EN: bits[30],
            LOCK2_EN: bits[29],
            LOCK3_EN: bits[28],
            LOCK_ABN_SPEED: bits[25..=27].load_le(),
            ABNORMAL_BEMF_THR: bits[22..=24].load_le(),
            NO_MTR_THR: bits[19..=21].load_le(),
            HW_LOCK_ILIMIT_MODE: bits[15..=18].load_le(),
            HW_LOCK_ILIMIT_DEG: bits[12..=14].load_le(),
            VM_UV_OV_HYS: bits[11],
            MIN_VM_MOTOR: bits[8..=10].load_le(),
            MIN_VM_MODE: bits[7],
            MAX_VM_MOTOR: bits[4..=6].load_le(),
            MAX_VM_MODE: bits[3],
            AUTO_RETRY_TIMES: bits[0..=2].load_le(),
        }
    }
}

impl From<FAULT_CONFIG2> for canopen_std_types::Value {
    fn from(value: FAULT_CONFIG2) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for FAULT_CONFIG2 {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => FAULT_CONFIG2);
impl_from!(FAULT_CONFIG2 => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => FAULT_CONFIG2;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: FAULT_CONFIG2 = 0x71422888.into();
        let right = FAULT_CONFIG2 {
            LOCK1_EN: true,
            LOCK2_EN: true,
            LOCK3_EN: true,
            LOCK_ABN_SPEED: 0,
            ABNORMAL_BEMF_THR: 5,
            NO_MTR_THR: 0,
            HW_LOCK_ILIMIT_MODE: 4,
            HW_LOCK_ILIMIT_DEG: 2,
            VM_UV_OV_HYS: true,
            MIN_VM_MOTOR: 0,
            MIN_VM_MODE: true,
            MAX_VM_MOTOR: 0,
            MAX_VM_MODE: true,
            AUTO_RETRY_TIMES: 0,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = FAULT_CONFIG2 {
            LOCK1_EN: true,
            LOCK2_EN: true,
            LOCK3_EN: true,
            LOCK_ABN_SPEED: 0,
            ABNORMAL_BEMF_THR: 5,
            NO_MTR_THR: 0,
            HW_LOCK_ILIMIT_MODE: 4,
            HW_LOCK_ILIMIT_DEG: 2,
            VM_UV_OV_HYS: true,
            MIN_VM_MOTOR: 0,
            MIN_VM_MODE: true,
            MAX_VM_MOTOR: 0,
            MAX_VM_MODE: true,
            AUTO_RETRY_TIMES: 0,
        }
        .into();

        let right = 0x71422888;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// 0xEC - Algorithm control register for debug
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct ALGO_DEBUG1 {
    /// Use to control the SPEED_MODE bits.
    pub SPEED_OVER_RIDE: bool,

    /// Digital Duty Command through I2C
    pub DIGITAL_SPEED_CTRL: u16,

    /// Use to disable Closed loop
    pub CLOSED_LOOP_DIS: bool,

    /// Force Align State Enable
    pub FORCE_ALIGN_EN: bool,

    /// Force Slow First Cycle Enable
    pub FORCE_SLOW_FIRST_CYCLE_EN: bool,

    /// Force IPD Enable
    pub FORCE_IPD_EN: bool,

    /// Force ISD enable
    pub FORCE_ISD_EN: bool,

    /// Force Align Angle State Source Select
    pub FORCE_ALIGN_ANGLE_SRC_SEL: bool,
}

impl ALGO_DEBUG1 {
    /// Offset address
    pub const ADDRESS: u16 = 0xEC;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "ALGO_DEBUG1";

    /// Encode data to LSB bytes
    pub fn to_le_bytes(self) -> [u8; 4] {
        let mut bytes = [0u8; 4];
        let raw: u32 = self.into();
        bytes[0..=3].copy_from_slice(&raw.to_le_bytes());
        bytes
    }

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

    /// Операция чтения
    pub fn op_read() -> Result<Operation, Error> {
        Ok(Operation::WriteRead {
            write_data: ControlWord {
                is_read_operation: true,
                crc_en: false,
                length: Self::LENGTH,
                address: Self::ADDRESS,
            }
            .to_le_bytes()?,
            read_size: Self::LENGTH,
        })
    }

    /// Операция записи
    pub fn op_write(self) -> Result<Operation, Error> {
        Ok(Operation::Write {
            write_data: [
                ControlWord {
                    is_read_operation: false,
                    crc_en: false,
                    length: ALGO_DEBUG1::LENGTH,
                    address: ALGO_DEBUG1::ADDRESS,
                }
                .to_le_bytes()?,
                self.to_le_bytes().to_vec(),
            ]
            .concat(),
        })
    }
}

impl From<ALGO_DEBUG1> for u32 {
    fn from(value: ALGO_DEBUG1) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits.set(31, value.SPEED_OVER_RIDE);
        bits[16..=30].store_le(value.DIGITAL_SPEED_CTRL);
        bits.set(15, value.CLOSED_LOOP_DIS);
        bits.set(14, value.FORCE_ALIGN_EN);
        bits.set(13, value.FORCE_SLOW_FIRST_CYCLE_EN);
        bits.set(12, value.FORCE_IPD_EN);
        bits.set(11, value.FORCE_ISD_EN);
        bits.set(10, value.FORCE_ALIGN_ANGLE_SRC_SEL);

        raw
    }
}

impl From<u32> for ALGO_DEBUG1 {
    fn from(raw: u32) -> Self {
        let bits = raw.view_bits::<Lsb0>();

        ALGO_DEBUG1 {
            SPEED_OVER_RIDE: bits[31],
            DIGITAL_SPEED_CTRL: bits[16..=30].load_le(),
            CLOSED_LOOP_DIS: bits[15],
            FORCE_ALIGN_EN: bits[14],
            FORCE_SLOW_FIRST_CYCLE_EN: bits[13],
            FORCE_IPD_EN: bits[12],
            FORCE_ISD_EN: bits[11],
            FORCE_ALIGN_ANGLE_SRC_SEL: bits[10],
        }
    }
}

impl From<ALGO_DEBUG1> for canopen_std_types::Value {
    fn from(value: ALGO_DEBUG1) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for ALGO_DEBUG1 {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => ALGO_DEBUG1);
impl_from!(ALGO_DEBUG1 => u32, canopen_std_types::Value);
impl_try_from!(canopen_std_types::Value => ALGO_DEBUG1;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = ALGO_DEBUG1 {
            SPEED_OVER_RIDE: true,
            DIGITAL_SPEED_CTRL: 1000,
            CLOSED_LOOP_DIS: false,
            FORCE_ALIGN_EN: false,
            FORCE_SLOW_FIRST_CYCLE_EN: false,
            FORCE_IPD_EN: false,
            FORCE_ISD_EN: false,
            FORCE_ALIGN_ANGLE_SRC_SEL: false,
        }
        .into();

        let right = 0x83E80000;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

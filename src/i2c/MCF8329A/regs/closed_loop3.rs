use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// Register to configure close loop settings 3
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct CLOSED_LOOP3 {
    /// 8-bit values for motor BEMF Constant
    pub MOTOR_BEMF_CONST: u8,

    /// 10-bit Kp value for Iq and Id PI loop.
    pub CURR_LOOP_KP: u16,

    /// 10-bit Ki value for Iq and Id PI loop.
    pub CURR_LOOP_KI: u16,

    /// 3 MSB bits for speed loop Kp.
    pub SPD_LOOP_KP: u16,
}

impl CLOSED_LOOP3 {
    /// Offset address
    pub const ADDRESS: u16 = 0x8C;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "CLOSED_LOOP3";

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
                    length: CLOSED_LOOP3::LENGTH,
                    address: CLOSED_LOOP3::ADDRESS,
                }
                .to_le_bytes()?,
                self.to_le_bytes().to_vec(),
            ]
            .concat(),
        })
    }
}

impl From<CLOSED_LOOP3> for u32 {
    fn from(value: CLOSED_LOOP3) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[23..=30].store_le(value.MOTOR_BEMF_CONST);
        bits[13..=22].store_le(value.CURR_LOOP_KP);
        bits[3..=11].store_le(value.CURR_LOOP_KI);
        bits[0..=2].store_le(value.SPD_LOOP_KP);

        raw
    }
}

impl From<u32> for CLOSED_LOOP3 {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            MOTOR_BEMF_CONST: bits[23..=30].load_le(),
            CURR_LOOP_KP: bits[13..=22].load_le(),
            CURR_LOOP_KI: bits[3..=11].load_le(),
            SPD_LOOP_KP: bits[0..=2].load_le(),
        }
    }
}

impl From<CLOSED_LOOP3> for canopen_std_types::Value {
    fn from(value: CLOSED_LOOP3) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for CLOSED_LOOP3 {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => CLOSED_LOOP3);
impl_from!(CLOSED_LOOP3 => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => CLOSED_LOOP3;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: CLOSED_LOOP3 = 0x0AAD0000.into();
        let right = CLOSED_LOOP3 {
            MOTOR_BEMF_CONST: 21,
            CURR_LOOP_KP: 360,
            CURR_LOOP_KI: 0,
            SPD_LOOP_KP: 0,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = CLOSED_LOOP3 {
            MOTOR_BEMF_CONST: 21,
            CURR_LOOP_KP: 360,
            CURR_LOOP_KI: 0,
            SPD_LOOP_KP: 0,
        }
        .into();

        let right = 0x0AAD0000;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

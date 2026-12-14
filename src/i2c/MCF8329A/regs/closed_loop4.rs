use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// Register to configure close loop settings 4
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct CLOSED_LOOP4 {
    /// 7 LSB bits for speed loop Kp.
    pub SPD_LOOP_KP: u8,

    /// 10 bit value for speed loop Ki.
    pub SPD_LOOP_KI: u16,

    /// 14-bit value for setting maximum value of Speed in electrical Hz.
    pub MAX_SPEED: u16,
}

impl CLOSED_LOOP4 {
    /// Offset address
    pub const ADDRESS: u16 = 0x8E;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "CLOSED_LOOP4";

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
                    length: CLOSED_LOOP4::LENGTH,
                    address: CLOSED_LOOP4::ADDRESS,
                }
                .to_le_bytes()?,
                self.to_le_bytes().to_vec(),
            ]
            .concat(),
        })
    }
}

impl Default for CLOSED_LOOP4 {
    fn default() -> Self {
        Self {
            SPD_LOOP_KP: 0,
            SPD_LOOP_KI: 0,
            MAX_SPEED: 1200,
        }
    }
}

impl From<CLOSED_LOOP4> for u32 {
    fn from(value: CLOSED_LOOP4) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[24..=30].store_le(value.SPD_LOOP_KP);
        bits[14..=23].store_le(value.SPD_LOOP_KI);
        bits[0..=13].store_le(value.MAX_SPEED);

        raw
    }
}

impl From<u32> for CLOSED_LOOP4 {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            SPD_LOOP_KP: bits[24..=30].load_le(),
            SPD_LOOP_KI: bits[14..=23].load_le(),
            MAX_SPEED: bits[0..=13].load_le(),
        }
    }
}

impl From<CLOSED_LOOP4> for canopen_std_types::Value {
    fn from(value: CLOSED_LOOP4) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for CLOSED_LOOP4 {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => CLOSED_LOOP4);
impl_from!(CLOSED_LOOP4 => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => CLOSED_LOOP4;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: CLOSED_LOOP4 = 0x000004B0.into();
        let right = CLOSED_LOOP4 {
            SPD_LOOP_KP: 0,
            SPD_LOOP_KI: 0,
            MAX_SPEED: 1200,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = CLOSED_LOOP4 {
            SPD_LOOP_KP: 0,
            SPD_LOOP_KI: 0,
            MAX_SPEED: 1200,
        }
        .into();

        let right = 0x000004B0;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

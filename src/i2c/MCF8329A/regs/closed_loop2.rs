use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// 0x8A - Register to configure close loop settings 2
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct CLOSED_LOOP2 {
    /// Motor stop option
    pub MTR_STOP: u8,

    /// Brake time during motor stop
    pub MTR_STOP_BRK_TIME: u8,

    /// Speed threshold for active spin down (% of MAX_SPEED)
    pub ACT_SPIN_THR: u8,

    /// Speed threshold below which brake is applied for BRAKE pin and Motor stop options (Low side
    /// Braking) (% of MAX_SPEED)
    pub BRAKE_SPEED_THRESHOLD: u8,

    /// 8-bit values for motor phase resistance
    pub MOTOR_RES: u8,

    /// 8-bit values for motor phase inductance
    pub MOTOR_IND: u8,
}

impl CLOSED_LOOP2 {
    /// Offset address
    pub const ADDRESS: u16 = 0x8A;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "CLOSED_LOOP2";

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
                    length: CLOSED_LOOP2::LENGTH,
                    address: CLOSED_LOOP2::ADDRESS,
                }
                .to_le_bytes()?,
                self.to_le_bytes().to_vec(),
            ]
            .concat(),
        })
    }
}

impl Default for CLOSED_LOOP2 {
    fn default() -> Self {
        Self {
            MTR_STOP: 0,
            MTR_STOP_BRK_TIME: 10,
            ACT_SPIN_THR: 10,
            BRAKE_SPEED_THRESHOLD: 13,
            MOTOR_RES: 0,
            MOTOR_IND: 0,
        }
    }
}

impl From<CLOSED_LOOP2> for u32 {
    fn from(value: CLOSED_LOOP2) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[28..=30].store_le(value.MTR_STOP);
        bits[24..=27].store_le(value.MTR_STOP_BRK_TIME);
        bits[20..=23].store_le(value.ACT_SPIN_THR);
        bits[16..=19].store_le(value.BRAKE_SPEED_THRESHOLD);
        bits[8..=15].store_le(value.MOTOR_RES);
        bits[0..=7].store_le(value.MOTOR_IND);

        raw
    }
}

impl From<u32> for CLOSED_LOOP2 {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            MTR_STOP: bits[28..=30].load_le(),
            MTR_STOP_BRK_TIME: bits[24..=27].load_le(),
            ACT_SPIN_THR: bits[20..=23].load_le(),
            BRAKE_SPEED_THRESHOLD: bits[16..=19].load_le(),
            MOTOR_RES: bits[8..=15].load_le(),
            MOTOR_IND: bits[0..=7].load_le(),
        }
    }
}

impl From<CLOSED_LOOP2> for canopen_std_types::Value {
    fn from(value: CLOSED_LOOP2) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for CLOSED_LOOP2 {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => CLOSED_LOOP2);
impl_from!(CLOSED_LOOP2 => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => CLOSED_LOOP2;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: CLOSED_LOOP2 = 0x0AAD0000.into();
        let right = CLOSED_LOOP2 {
            MTR_STOP: 0,
            MTR_STOP_BRK_TIME: 10,
            ACT_SPIN_THR: 10,
            BRAKE_SPEED_THRESHOLD: 13,
            MOTOR_RES: 0,
            MOTOR_IND: 0,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = CLOSED_LOOP2 {
            MTR_STOP: 0,
            MTR_STOP_BRK_TIME: 10,
            ACT_SPIN_THR: 10,
            BRAKE_SPEED_THRESHOLD: 13,
            MOTOR_RES: 0,
            MOTOR_IND: 0,
        }
        .into();

        let right = 0x0AAD0000;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

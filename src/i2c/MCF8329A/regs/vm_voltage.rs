use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// Supply voltage register
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct VM_VOLTAGE {
    /// 32-bit value indicating dc bus voltage
    pub voltage: f32,
}

impl VM_VOLTAGE {
    /// Offset address
    pub const ADDRESS: u16 = 0x45C;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "VM_VOLTAGE";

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
}

impl From<VM_VOLTAGE> for u32 {
    fn from(value: VM_VOLTAGE) -> Self {
        value.voltage as u32
    }
}

impl From<u32> for VM_VOLTAGE {
    fn from(value: u32) -> Self {
        Self {
            voltage: value as f32 * 60.0 / 2.0f32.powf(27.0),
        }
    }
}

impl From<VM_VOLTAGE> for canopen_std_types::Value {
    fn from(value: VM_VOLTAGE) -> Self {
        canopen_std_types::Value::Real32(value.voltage)
    }
}

impl TryFrom<canopen_std_types::Value> for VM_VOLTAGE {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let voltage = value.get_real32()?;
        Ok(Self { voltage })
    }
}

impl_from!(u32 => VM_VOLTAGE);
impl_from!(VM_VOLTAGE => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => VM_VOLTAGE;
    Error = canopen_std_types::Error);

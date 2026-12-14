use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// 0xAE - Register to configure gated driver settings 2
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct GD_CONFIG2 {
    /// Base current (15 bit value) calculated based on gain settings
    pub base_current: u16,
}

impl GD_CONFIG2 {
    /// Offset address
    pub const ADDRESS: u16 = 0xAE;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "GD_CONFIG2";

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
                    length: GD_CONFIG2::LENGTH,
                    address: GD_CONFIG2::ADDRESS,
                }
                .to_le_bytes()?,
                self.to_le_bytes().to_vec(),
            ]
            .concat(),
        })
    }
}

impl From<GD_CONFIG2> for u32 {
    fn from(value: GD_CONFIG2) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[0..=14].store_le(value.base_current);

        raw
    }
}

impl From<u32> for GD_CONFIG2 {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            base_current: bits[0..=14].load_le(),
        }
    }
}

impl From<GD_CONFIG2> for canopen_std_types::Value {
    fn from(value: GD_CONFIG2) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for GD_CONFIG2 {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => GD_CONFIG2);
impl_from!(GD_CONFIG2 => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => GD_CONFIG2;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: GD_CONFIG2 = 0x00000400.into();
        let right = GD_CONFIG2 { base_current: 1024 };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = GD_CONFIG2 { base_current: 1024 }.into();

        let right = 0x00000400;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

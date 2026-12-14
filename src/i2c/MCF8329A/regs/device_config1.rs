use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// 0xA6 - Register to configure device
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct DEVICE_CONFIG1 {
    /// Enable Maximum Torque Per Ampere Operation
    pub MTPA_EN: bool,

    /// Pin 33 configuration
    pub DAC_SOX_ANA_CONFIG: u8,

    /// I2C slave address
    pub I2C_SLAVE_ADDR: u8,

    /// Slew Rate Control for I2C Pins
    pub SLEW_RATE_I2C_PINS: u8,

    /// Internal Pull up Enable for nFault and FG Pins
    pub PULLUP_ENABLE: bool,

    /// Maximum DC Bus Voltage Configuration (V)
    pub BUS_VOLT: u8,
}

impl DEVICE_CONFIG1 {
    /// Offset address
    pub const ADDRESS: u16 = 0xA6;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "DEVICE_CONFIG1";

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
                    length: DEVICE_CONFIG1::LENGTH,
                    address: DEVICE_CONFIG1::ADDRESS,
                }
                .to_le_bytes()?,
                self.to_le_bytes().to_vec(),
            ]
            .concat(),
        })
    }
}

impl From<DEVICE_CONFIG1> for u32 {
    fn from(value: DEVICE_CONFIG1) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits.set(30, value.MTPA_EN);
        bits[28..=29].store_le(value.DAC_SOX_ANA_CONFIG);
        bits[20..=26].store_le(value.I2C_SLAVE_ADDR);
        bits[3..=4].store_le(value.SLEW_RATE_I2C_PINS);
        bits.set(2, value.PULLUP_ENABLE);
        bits[0..=1].store_le(value.BUS_VOLT);

        raw
    }
}

impl From<u32> for DEVICE_CONFIG1 {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            MTPA_EN: bits[30],
            DAC_SOX_ANA_CONFIG: bits[28..=29].load_le(),
            I2C_SLAVE_ADDR: bits[20..=26].load_le(),
            SLEW_RATE_I2C_PINS: bits[3..=4].load_le(),
            PULLUP_ENABLE: bits[2],
            BUS_VOLT: bits[0..=1].load_le(),
        }
    }
}

impl From<DEVICE_CONFIG1> for canopen_std_types::Value {
    fn from(value: DEVICE_CONFIG1) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for DEVICE_CONFIG1 {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => DEVICE_CONFIG1);
impl_from!(DEVICE_CONFIG1 => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => DEVICE_CONFIG1;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: DEVICE_CONFIG1 = 0x00100002.into();
        let right = DEVICE_CONFIG1 {
            MTPA_EN: false,
            DAC_SOX_ANA_CONFIG: 0,
            I2C_SLAVE_ADDR: 1,
            SLEW_RATE_I2C_PINS: 0,
            PULLUP_ENABLE: false,
            BUS_VOLT: 2,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = DEVICE_CONFIG1 {
            MTPA_EN: false,
            DAC_SOX_ANA_CONFIG: 0,
            I2C_SLAVE_ADDR: 1,
            SLEW_RATE_I2C_PINS: 0,
            PULLUP_ENABLE: false,
            BUS_VOLT: 2,
        }
        .into();

        let right = 0x00100002;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

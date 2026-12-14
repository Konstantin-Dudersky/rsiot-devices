use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// 0xA8 - Register to configure device
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct DEVICE_CONFIG2 {
    /// Input frequency on speed pin for control mode as "controlled by frequency speed pin input"
    /// that corresponds to 100% duty cycle Input duty cycle = Input frequency / INPUT_MAXIMUM_FREQ
    pub INPUT_MAXIMUM_FREQ: u16,

    /// Device enters sleep mode when input source is held at or below the sleep entry threshold for
    /// SLEEP_ENTRY_TIME
    pub SLEEP_ENTRY_TIME: u8,

    /// Adjust voltage gain at 1ms rate for optimal voltage resolution at all voltage levels
    pub DYNAMIC_VOLTAGE_GAIN_EN: bool,

    /// Device mode select
    pub DEV_MODE: bool,

    /// Clock Source
    pub CLK_SEL: u8,

    /// Enable External Clock mode
    pub EXT_CLK_EN: bool,

    /// External Clock Configuration
    pub EXT_CLK_CONFIG: u8,

    /// Enable external Watch Dog
    pub EXT_WD_EN: bool,

    /// External Watchdog Configuration in I2C mode
    pub EXT_WD_CONFIG: u8,

    /// External Watchdog Fault Mode
    pub EXT_WD_FAULT_MODE: bool,
}

impl DEVICE_CONFIG2 {
    /// Offset address
    pub const ADDRESS: u16 = 0xA8;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "DEVICE_CONFIG2";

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
                    length: DEVICE_CONFIG2::LENGTH,
                    address: DEVICE_CONFIG2::ADDRESS,
                }
                .to_le_bytes()?,
                self.to_le_bytes().to_vec(),
            ]
            .concat(),
        })
    }
}

impl From<DEVICE_CONFIG2> for u32 {
    fn from(value: DEVICE_CONFIG2) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[16..=30].store_le(value.INPUT_MAXIMUM_FREQ);
        bits[14..=15].store_le(value.SLEEP_ENTRY_TIME);
        bits.set(12, value.DYNAMIC_VOLTAGE_GAIN_EN);
        bits.set(11, value.DEV_MODE);
        bits[9..=10].store_le(value.CLK_SEL);
        bits.set(8, value.EXT_CLK_EN);
        bits[5..=7].store_le(value.EXT_CLK_CONFIG);
        bits.set(4, value.EXT_WD_EN);
        bits[2..=3].store_le(value.EXT_WD_CONFIG);
        bits.set(0, value.EXT_WD_FAULT_MODE);

        raw
    }
}

impl From<u32> for DEVICE_CONFIG2 {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            INPUT_MAXIMUM_FREQ: bits[16..=30].load_le(),
            SLEEP_ENTRY_TIME: bits[14..=15].load_le(),
            DYNAMIC_VOLTAGE_GAIN_EN: bits[12],
            DEV_MODE: bits[11],
            CLK_SEL: bits[9..=10].load_le(),
            EXT_CLK_EN: bits[8],
            EXT_CLK_CONFIG: bits[5..=7].load_le(),
            EXT_WD_EN: bits[4],
            EXT_WD_CONFIG: bits[2..=3].load_le(),
            EXT_WD_FAULT_MODE: bits[0],
        }
    }
}

impl From<DEVICE_CONFIG2> for canopen_std_types::Value {
    fn from(value: DEVICE_CONFIG2) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for DEVICE_CONFIG2 {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => DEVICE_CONFIG2);
impl_from!(DEVICE_CONFIG2 => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => DEVICE_CONFIG2;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: DEVICE_CONFIG2 = 0x03E8C00C.into();
        let right = DEVICE_CONFIG2 {
            INPUT_MAXIMUM_FREQ: 1000,
            SLEEP_ENTRY_TIME: 3,
            DYNAMIC_VOLTAGE_GAIN_EN: false,
            DEV_MODE: false,
            CLK_SEL: 0,
            EXT_CLK_EN: false,
            EXT_CLK_CONFIG: 0,
            EXT_WD_EN: false,
            EXT_WD_CONFIG: 3,
            EXT_WD_FAULT_MODE: false,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = DEVICE_CONFIG2 {
            INPUT_MAXIMUM_FREQ: 1000,
            SLEEP_ENTRY_TIME: 3,
            DYNAMIC_VOLTAGE_GAIN_EN: false,
            DEV_MODE: false,
            CLK_SEL: 0,
            EXT_CLK_EN: false,
            EXT_CLK_CONFIG: 0,
            EXT_WD_EN: false,
            EXT_WD_CONFIG: 3,
            EXT_WD_FAULT_MODE: false,
        }
        .into();

        let right = 0x03E8C00C;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

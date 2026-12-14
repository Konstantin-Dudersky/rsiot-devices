use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{i2c::MCF8329A::Error, impl_from, impl_try_from};

use super::ControlWord;

/// 0xEA - Device control register
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct ALGO_CTRL1 {
    /// Write the configuration to EEPROM
    pub EEPROM_WRT: bool,

    /// Read the default configuration from EEPROM
    pub EEPROM_READ: bool,

    /// Clears all faults
    pub CLR_FLT: bool,

    /// Clears fault retry count
    pub CLR_FLT_RETRY_COUNT: bool,

    /// EEPROM write access key
    pub EEPROM_WRITE_ACCESS_KEY: u8,

    /// 9-bit value (in degrees) used during forced Align state (FORCE_ALIGN_EN = 1)
    pub FORCED_ALIGN_ANGLE: u16,

    /// RAM bit to tickle watchdog in I2C mode
    pub WATCHDOG_TICKLE: bool,

    /// Sets ID Ref (% of BASE_CURRENT) when motor is in closed loop operation
    pub FLUX_MODE_REFERENCE: u16,
}

impl ALGO_CTRL1 {
    /// Offset address
    pub const ADDRESS: u16 = 0xEA;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "ALGO_CTRL1";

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
                    length: ALGO_CTRL1::LENGTH,
                    address: ALGO_CTRL1::ADDRESS,
                }
                .to_le_bytes()?,
                self.to_le_bytes().to_vec(),
            ]
            .concat(),
        })
    }
}

impl From<ALGO_CTRL1> for u32 {
    fn from(value: ALGO_CTRL1) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits.set(31, value.EEPROM_WRT);
        bits.set(30, value.EEPROM_READ);
        bits.set(29, value.CLR_FLT);
        bits.set(28, value.CLR_FLT_RETRY_COUNT);
        bits[20..=27].store_le(value.EEPROM_WRITE_ACCESS_KEY);
        bits[11..=19].store_le(value.FORCED_ALIGN_ANGLE);
        bits.set(10, value.WATCHDOG_TICKLE);
        bits[0..=9].store_le(value.FLUX_MODE_REFERENCE);

        raw
    }
}

impl From<u32> for ALGO_CTRL1 {
    fn from(raw: u32) -> Self {
        let bits = raw.view_bits::<Lsb0>();
        ALGO_CTRL1 {
            EEPROM_WRT: bits[31],
            EEPROM_READ: bits[30],
            CLR_FLT: bits[29],
            CLR_FLT_RETRY_COUNT: bits[28],
            EEPROM_WRITE_ACCESS_KEY: bits[20..=27].load_le(),
            FORCED_ALIGN_ANGLE: bits[11..=19].load_le(),
            WATCHDOG_TICKLE: bits[10],
            FLUX_MODE_REFERENCE: bits[0..=9].load_le(),
        }
    }
}

impl From<ALGO_CTRL1> for canopen_std_types::Value {
    fn from(value: ALGO_CTRL1) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for ALGO_CTRL1 {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => ALGO_CTRL1);
impl_from!(ALGO_CTRL1 => u32, canopen_std_types::Value);
impl_try_from!(canopen_std_types::Value => ALGO_CTRL1;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = ALGO_CTRL1 {
            EEPROM_WRT: false,
            EEPROM_READ: true,
            CLR_FLT: false,
            CLR_FLT_RETRY_COUNT: false,
            EEPROM_WRITE_ACCESS_KEY: 0,
            FORCED_ALIGN_ANGLE: 0,
            WATCHDOG_TICKLE: false,
            FLUX_MODE_REFERENCE: 0,
        }
        .into();

        let right = 0x40000000;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }

    #[test]
    fn test_to_le_bytes() -> anyhow::Result<()> {
        let left = ALGO_CTRL1 {
            EEPROM_WRT: false,
            EEPROM_READ: true,
            CLR_FLT: false,
            CLR_FLT_RETRY_COUNT: false,
            EEPROM_WRITE_ACCESS_KEY: 0,
            FORCED_ALIGN_ANGLE: 0,
            WATCHDOG_TICKLE: false,
            FLUX_MODE_REFERENCE: 0,
        }
        .to_le_bytes();
        let right = [0x00, 0x00, 0x00, 0x40];

        assert_eq!(left, right, "{:?} - {:?}", left, right);
        Ok(())
    }
}

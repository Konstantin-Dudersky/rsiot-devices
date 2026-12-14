use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// Status of various MPET parameters
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct ALGO_STATUS_MPET {
    /// Indicates status of BEMF constant measurement
    pub MPET_KE_STATUS: bool,

    /// Indicates status of mechanical parameter measurement
    pub MPET_MECH_STATUS: bool,

    /// 4-bit value indicating PWM frequency used during BEMF constant measurement
    pub MPET_PWM_FREQ: u8,
}

impl ALGO_STATUS_MPET {
    /// Offset address
    pub const ADDRESS: u16 = 0xE8;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "ALGO_STATUS_MPET";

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

impl From<u32> for ALGO_STATUS_MPET {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            MPET_KE_STATUS: bits[29],
            MPET_MECH_STATUS: bits[28],
            MPET_PWM_FREQ: bits[24..=27].load_le(),
        }
    }
}

impl From<ALGO_STATUS_MPET> for u32 {
    fn from(value: ALGO_STATUS_MPET) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();
        bits.set(29, value.MPET_KE_STATUS);
        bits.set(28, value.MPET_MECH_STATUS);
        bits[24..=27].store_le(value.MPET_PWM_FREQ);
        raw
    }
}

impl From<ALGO_STATUS_MPET> for canopen_std_types::Value {
    fn from(value: ALGO_STATUS_MPET) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for ALGO_STATUS_MPET {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => ALGO_STATUS_MPET);
impl_from!(ALGO_STATUS_MPET => u32, canopen_std_types::Value);
impl_try_from!(canopen_std_types::Value => ALGO_STATUS_MPET;
    Error = canopen_std_types::Error);

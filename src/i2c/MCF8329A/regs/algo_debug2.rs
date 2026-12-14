use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// Algorithm control register for debug
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct ALGO_DEBUG2 {
    /// use to do the recirculation at specific sector during force motor stop condition
    pub FORCE_RECIRCULATE_STOP_SECTOR: u8,

    /// Force recirculate stop Enable
    pub FORCE_RECIRCULATE_STOP_EN: bool,

    /// Use to control the FORCE_VD_CURRENT_LOOP_DIS and FORCE_VQ_CURRENT_LOOP_DIS. If
    /// CURRENT_LOOP_DIS = '1', Current loop and speed loop are disabled
    pub CURRENT_LOOP_DIS: bool,

    /// Sets Vd when current loop and speed loop are disabled If CURRENT_LOOP_DIS = 0b1, then Vd is
    /// control using FORCE_VD_CURRENT_LOOP_DIS
    pub FORCE_VD_CURRENT_LOOP_DIS: u16,

    /// Sets Vq when current loop and speed loop are disabled If CURRENT_LOOP_DIS = 0b1, then Vq is
    /// control using FORCE_VQ_CURRENT_LOOP_DIS
    pub FORCE_VQ_CURRENT_LOOP_DIS: u16,

    /// Initiates motor parameter measurement routine when set to 1
    pub MPET_CMD: bool,

    /// Enables motor BEMF constant measurement during motor parameter measurement routine
    pub MPET_KE: bool,

    /// Enables motor mechanical parameter measurement during motor parameter measurement routine
    pub MPET_MECH: bool,

    /// Write measured parameters to shadow register when set to 1
    pub MPET_WRITE_SHADOW: bool,
}

impl ALGO_DEBUG2 {
    /// Offset address
    pub const ADDRESS: u16 = 0xEE;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "ALGO_DEBUG2";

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
                    length: ALGO_DEBUG2::LENGTH,
                    address: ALGO_DEBUG2::ADDRESS,
                }
                .to_le_bytes()?,
                self.to_le_bytes().to_vec(),
            ]
            .concat(),
        })
    }
}

impl From<ALGO_DEBUG2> for u32 {
    fn from(value: ALGO_DEBUG2) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[28..=30].store_le(value.FORCE_RECIRCULATE_STOP_SECTOR);
        bits.set(27, value.FORCE_RECIRCULATE_STOP_EN);
        bits.set(26, value.CURRENT_LOOP_DIS);
        bits[16..=25].store_le(value.FORCE_VD_CURRENT_LOOP_DIS);
        bits[6..=15].store_le(value.FORCE_VQ_CURRENT_LOOP_DIS);
        bits.set(5, value.MPET_CMD);
        bits.set(2, value.MPET_KE);
        bits.set(1, value.MPET_MECH);
        bits.set(0, value.MPET_WRITE_SHADOW);

        raw
    }
}

impl From<u32> for ALGO_DEBUG2 {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            FORCE_RECIRCULATE_STOP_SECTOR: bits[28..=30].load_le(),
            FORCE_RECIRCULATE_STOP_EN: bits[27],
            CURRENT_LOOP_DIS: bits[26],
            FORCE_VD_CURRENT_LOOP_DIS: bits[16..=25].load_le(),
            FORCE_VQ_CURRENT_LOOP_DIS: bits[6..=15].load_le(),
            MPET_CMD: bits[5],
            MPET_KE: bits[2],
            MPET_MECH: bits[1],
            MPET_WRITE_SHADOW: bits[0],
        }
    }
}

impl From<ALGO_DEBUG2> for canopen_std_types::Value {
    fn from(value: ALGO_DEBUG2) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for ALGO_DEBUG2 {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => ALGO_DEBUG2);
impl_from!(ALGO_DEBUG2 => u32, canopen_std_types::Value);
impl_try_from!(canopen_std_types::Value => ALGO_DEBUG2;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = ALGO_DEBUG2 {
            FORCE_RECIRCULATE_STOP_SECTOR: 0,
            FORCE_RECIRCULATE_STOP_EN: false,
            CURRENT_LOOP_DIS: false,
            FORCE_VD_CURRENT_LOOP_DIS: 0,
            FORCE_VQ_CURRENT_LOOP_DIS: 0,
            MPET_CMD: false,
            MPET_KE: false,
            MPET_MECH: false,
            MPET_WRITE_SHADOW: false,
        }
        .into();

        let right = 0x00000000;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

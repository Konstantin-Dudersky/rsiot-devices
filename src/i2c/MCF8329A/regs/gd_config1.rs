use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// 0xAC - Register to configure gated driver settings 1
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct GD_CONFIG1 {
    /// Bootstrap Capacitor Charging Time
    pub bst_chrg_time: u8,

    /// Sense Over Current Fault Mode
    pub sns_flt_mode: bool,

    /// VDS Over Current Fault Mode
    pub vds_flt_mode: bool,

    /// BST Under Voltage Fault Mode
    pub bst_uv_mode: bool,

    /// GVDD Under Voltage Fault Mode
    pub gvdd_uv_mode: bool,

    /// Disable BST Fault
    pub dis_bst_flt: bool,

    /// OTS Auto recovery
    pub ots_auto_recovery: bool,

    /// Disable Sense Fault
    pub dis_sns_flt: bool,

    /// Disable VDS Fault
    pub dis_vds_flt: bool,

    /// Select the VDS_OCP Levels
    pub sel_vds_lvl: u8,

    /// Current Sense Amplifier (CSA) Gain
    pub CSA_GAIN: u8,
}

impl GD_CONFIG1 {
    /// Offset address
    pub const ADDRESS: u16 = 0xAC;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "GD_CONFIG1";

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
                    length: GD_CONFIG1::LENGTH,
                    address: GD_CONFIG1::ADDRESS,
                }
                .to_le_bytes()?,
                self.to_le_bytes().to_vec(),
            ]
            .concat(),
        })
    }
}

impl Default for GD_CONFIG1 {
    fn default() -> Self {
        Self {
            bst_chrg_time: 0,
            sns_flt_mode: false,
            vds_flt_mode: false,
            bst_uv_mode: false,
            gvdd_uv_mode: false,
            dis_bst_flt: false,
            ots_auto_recovery: true,
            dis_sns_flt: false,
            dis_vds_flt: false,
            sel_vds_lvl: 15,
            CSA_GAIN: 3,
        }
    }
}

impl From<GD_CONFIG1> for u32 {
    fn from(value: GD_CONFIG1) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits[24..=25].store_le(value.bst_chrg_time);
        bits.set(23, value.sns_flt_mode);
        bits.set(22, value.vds_flt_mode);
        bits.set(21, value.bst_uv_mode);
        bits.set(20, value.gvdd_uv_mode);
        bits.set(16, value.dis_bst_flt);
        bits.set(15, value.ots_auto_recovery);
        bits.set(9, value.dis_sns_flt);
        bits.set(8, value.dis_vds_flt);
        bits[3..=6].store_le(value.sel_vds_lvl);
        bits[0..=1].store_le(value.CSA_GAIN);

        raw
    }
}

impl From<u32> for GD_CONFIG1 {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            bst_chrg_time: bits[24..=25].load_le(),
            sns_flt_mode: bits[23],
            vds_flt_mode: bits[22],
            bst_uv_mode: bits[21],
            gvdd_uv_mode: bits[20],
            dis_bst_flt: bits[16],
            ots_auto_recovery: bits[15],
            dis_sns_flt: bits[9],
            dis_vds_flt: bits[8],
            sel_vds_lvl: bits[3..=6].load_le(),
            CSA_GAIN: bits[0..=1].load_le(),
        }
    }
}

impl From<GD_CONFIG1> for canopen_std_types::Value {
    fn from(value: GD_CONFIG1) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for GD_CONFIG1 {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => GD_CONFIG1);
impl_from!(GD_CONFIG1 => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => GD_CONFIG1;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: GD_CONFIG1 = 0x0000807B.into();
        let right = GD_CONFIG1 {
            bst_chrg_time: 0,
            sns_flt_mode: false,
            vds_flt_mode: false,
            bst_uv_mode: false,
            gvdd_uv_mode: false,
            dis_bst_flt: false,
            ots_auto_recovery: true,
            dis_sns_flt: false,
            dis_vds_flt: false,
            sel_vds_lvl: 15,
            CSA_GAIN: 3,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = GD_CONFIG1 {
            bst_chrg_time: 0,
            sns_flt_mode: false,
            vds_flt_mode: false,
            bst_uv_mode: false,
            gvdd_uv_mode: false,
            dis_bst_flt: false,
            ots_auto_recovery: true,
            dis_sns_flt: false,
            dis_vds_flt: false,
            sel_vds_lvl: 15,
            CSA_GAIN: 3,
        }
        .into();

        let right = 0x0000807B;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

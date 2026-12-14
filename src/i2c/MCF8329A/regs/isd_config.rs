use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// Register to configure initial speed detect settings
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct ISD_CONFIG {
    /// ISD Enable
    pub isd_en: bool,

    /// Brake enable during MSS
    pub break_en: bool,

    /// Hi-Z enable during MSS
    pub hiz_en: bool,

    /// Reverse Drive Enable
    pub rvs_dr_en: bool,

    /// Resynchronization Enable
    pub resync_en: bool,

    /// Minimum Speed threshold to resynchronize to close loop (% of MAX_SPEED)
    pub fw_drv_resyn_thr: u8,

    /// Blanking time before current is sampled from the PWM Edge
    pub single_shunt_blanking_time: u8,

    /// Brake time during MSS
    pub brk_time: u8,

    /// Hi-Z time during MSS
    pub hiz_time: u8,

    /// BEMF threshold to detect if motor is stationary
    pub stat_detect_thr: u8,

    /// Speed threshold used to transition to open loop during reverse drive (% of MAX_SPEED)
    pub rev_drv_handoff_thr: u8,

    /// Open loop current limit during reverse drive (% of BASE_CURRENT)
    pub rev_drv_open_loop_current: u8,
}

impl ISD_CONFIG {
    /// Offset address
    pub const ADDRESS: u16 = 0x80;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "ISD_CONFIG";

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

impl From<u32> for ISD_CONFIG {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            isd_en: bits[30],
            break_en: bits[29],
            hiz_en: bits[28],
            rvs_dr_en: bits[27],
            resync_en: bits[26],
            fw_drv_resyn_thr: bits[22..=25].load_le(),
            single_shunt_blanking_time: bits[17..=20].load_le(),
            brk_time: bits[13..=16].load_le(),
            hiz_time: bits[9..=12].load_le(),
            stat_detect_thr: bits[6..=8].load_le(),
            rev_drv_handoff_thr: bits[2..=5].load_le(),
            rev_drv_open_loop_current: bits[0..=1].load_le(),
        }
    }
}

impl From<ISD_CONFIG> for u32 {
    fn from(value: ISD_CONFIG) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits.set(30, value.isd_en);
        bits.set(29, value.break_en);
        bits.set(28, value.hiz_en);
        bits.set(27, value.rvs_dr_en);
        bits.set(26, value.resync_en);
        bits[22..=25].store_le(value.fw_drv_resyn_thr);
        bits[17..=20].store_le(value.single_shunt_blanking_time);
        bits[13..=16].store_le(value.brk_time);
        bits[9..=12].store_le(value.hiz_time);
        bits[6..=8].store_le(value.stat_detect_thr);
        bits[2..=5].store_le(value.rev_drv_handoff_thr);
        bits[0..=1].store_le(value.rev_drv_open_loop_current);

        raw
    }
}

impl From<ISD_CONFIG> for canopen_std_types::Value {
    fn from(value: ISD_CONFIG) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for ISD_CONFIG {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => ISD_CONFIG);
impl_from!(ISD_CONFIG => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => ISD_CONFIG;
    Error = canopen_std_types::Error);

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_u32() -> anyhow::Result<()> {
        let left: ISD_CONFIG = 0x6482D4A1.into();
        let right = ISD_CONFIG {
            isd_en: true,
            break_en: true,
            hiz_en: false,
            rvs_dr_en: false,
            resync_en: true,
            fw_drv_resyn_thr: 2,
            single_shunt_blanking_time: 1,
            brk_time: 6,
            hiz_time: 10,
            stat_detect_thr: 2,
            rev_drv_handoff_thr: 8,
            rev_drv_open_loop_current: 1,
        };

        assert_eq!(left, right);

        Ok(())
    }

    #[test]
    fn test_to_u32() -> anyhow::Result<()> {
        let left: u32 = ISD_CONFIG {
            isd_en: true,
            break_en: true,
            hiz_en: false,
            rvs_dr_en: false,
            resync_en: true,
            fw_drv_resyn_thr: 2,
            single_shunt_blanking_time: 1,
            brk_time: 6,
            hiz_time: 10,
            stat_detect_thr: 2,
            rev_drv_handoff_thr: 8,
            rev_drv_open_loop_current: 1,
        }
        .into();

        let right = 0x6482D4A1;

        assert_eq!(left, right, "{:X} - {:X}", left, right);
        Ok(())
    }
}

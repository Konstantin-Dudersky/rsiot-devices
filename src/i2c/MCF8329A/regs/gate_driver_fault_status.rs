use bitvec::{order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// Status of various gate driver faults
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct GATE_DRIVER_FAULT_STATUS {
    /// Logic OR of driver fault registers
    pub DRIVER_FAULT: bool,

    /// Over Temperature Fault
    pub OTS_FAULT: bool,

    /// Overcurrent VDS Fault status
    pub OCP_VDS_FAULT: bool,

    /// Overcurrent Sense Fault status
    pub OCP_SNS_FAULT: bool,

    /// Boot Strap UV protection status
    pub BST_UV_FAULT: bool,

    /// GVDD UV fault status
    pub GVDD_UV_FLT: bool,

    /// DRV OFF STATUS
    pub DRV_OFF: bool,
}

impl GATE_DRIVER_FAULT_STATUS {
    /// Offset address
    pub const ADDRESS: u16 = 0xE0;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "GATE_DRIVER_FAULT_STATUS";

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

impl From<GATE_DRIVER_FAULT_STATUS> for u32 {
    fn from(value: GATE_DRIVER_FAULT_STATUS) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();
        bits.set(31, value.DRIVER_FAULT);
        bits.set(29, value.OTS_FAULT);
        bits.set(28, value.OCP_VDS_FAULT);
        bits.set(27, value.OCP_SNS_FAULT);
        bits.set(26, value.BST_UV_FAULT);
        bits.set(25, value.GVDD_UV_FLT);
        bits.set(24, value.DRV_OFF);
        raw
    }
}

impl From<u32> for GATE_DRIVER_FAULT_STATUS {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            DRIVER_FAULT: bits[31],
            OTS_FAULT: bits[29],
            OCP_VDS_FAULT: bits[28],
            OCP_SNS_FAULT: bits[27],
            BST_UV_FAULT: bits[26],
            GVDD_UV_FLT: bits[25],
            DRV_OFF: bits[24],
        }
    }
}

impl From<GATE_DRIVER_FAULT_STATUS> for canopen_std_types::Value {
    fn from(value: GATE_DRIVER_FAULT_STATUS) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for GATE_DRIVER_FAULT_STATUS {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => GATE_DRIVER_FAULT_STATUS);
impl_from!(GATE_DRIVER_FAULT_STATUS => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => GATE_DRIVER_FAULT_STATUS;
    Error = canopen_std_types::Error);

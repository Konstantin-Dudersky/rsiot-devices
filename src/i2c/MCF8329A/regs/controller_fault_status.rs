use bitvec::{order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// Status of various controller faults
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Serialize)]
pub struct CONTROLLER_FAULT_STATUS {
    /// Logic OR of Controller FAULT status registers
    pub CONTROLLER_FAULT: bool,

    /// Indicates IPD frequency fault
    pub IPD_FREQ_FAULT: bool,

    /// Indicates IPD T1 fault
    pub IPD_T1_FAULT: bool,

    /// Indicates status of Bus Current limit
    pub BUS_CURRENT_LIMIT_STATUS: bool,

    /// Indicates error during BEMF constant measurement
    pub MPET_BEMF_FAULT: bool,

    /// Indicates Abnormal speed motor lock condition
    pub ABN_SPEED: bool,

    /// Indicates Abnormal BEMF motor lock condition
    pub ABN_BEMF: bool,

    /// Indicates No Motor fault
    pub NO_MTR: bool,

    /// Indicates when one of the motor lock is triggered
    pub MTR_LCK: bool,

    /// Indicates Lock Ilimit fault
    pub LOCK_LIMIT: bool,

    /// Indicates Hardware Lock Ilimit fault
    pub HW_LOCK_LIMIT: bool,

    /// Indicates DC bus undervoltage fault
    pub DCBUS_UNDER_VOLTAGE: bool,

    /// Indicates DC bus overvoltage fault
    pub DCBUS_OVER_VOLTAGE: bool,

    /// Indicates speed loop saturation
    pub SPEED_LOOP_SATURATION: bool,

    /// Indicates current loop saturation
    pub CURRENT_LOOP_SATURATION: bool,

    /// indicates Watchdog fault
    pub WATCHDOG_FAULT: bool,
}

impl CONTROLLER_FAULT_STATUS {
    /// Offset address
    pub const ADDRESS: u16 = 0xE2;

    /// Length in bytes
    pub const LENGTH: usize = 4;

    /// Register name
    pub const NAME: &str = "CONTROLLER_FAULT_STATUS";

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

impl From<CONTROLLER_FAULT_STATUS> for u32 {
    fn from(value: CONTROLLER_FAULT_STATUS) -> Self {
        let mut raw = 0u32;
        let bits = raw.view_bits_mut::<Lsb0>();
        bits.set(31, value.CONTROLLER_FAULT);
        bits.set(29, value.IPD_FREQ_FAULT);
        bits.set(28, value.IPD_T1_FAULT);
        bits.set(26, value.BUS_CURRENT_LIMIT_STATUS);
        bits.set(24, value.MPET_BEMF_FAULT);
        bits.set(23, value.ABN_SPEED);
        bits.set(22, value.ABN_BEMF);
        bits.set(21, value.NO_MTR);
        bits.set(20, value.MTR_LCK);
        bits.set(19, value.LOCK_LIMIT);
        bits.set(18, value.HW_LOCK_LIMIT);
        bits.set(17, value.DCBUS_UNDER_VOLTAGE);
        bits.set(16, value.DCBUS_OVER_VOLTAGE);
        bits.set(15, value.SPEED_LOOP_SATURATION);
        bits.set(14, value.CURRENT_LOOP_SATURATION);
        bits.set(3, value.WATCHDOG_FAULT);
        raw
    }
}

impl From<u32> for CONTROLLER_FAULT_STATUS {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            CONTROLLER_FAULT: bits[31],
            IPD_FREQ_FAULT: bits[29],
            IPD_T1_FAULT: bits[28],
            BUS_CURRENT_LIMIT_STATUS: bits[26],
            MPET_BEMF_FAULT: bits[24],
            ABN_SPEED: bits[23],
            ABN_BEMF: bits[22],
            NO_MTR: bits[21],
            MTR_LCK: bits[20],
            LOCK_LIMIT: bits[19],
            HW_LOCK_LIMIT: bits[18],
            DCBUS_UNDER_VOLTAGE: bits[17],
            DCBUS_OVER_VOLTAGE: bits[16],
            SPEED_LOOP_SATURATION: bits[15],
            CURRENT_LOOP_SATURATION: bits[14],
            WATCHDOG_FAULT: bits[3],
        }
    }
}

impl From<CONTROLLER_FAULT_STATUS> for canopen_std_types::Value {
    fn from(value: CONTROLLER_FAULT_STATUS) -> Self {
        canopen_std_types::Value::Unsigned32(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for CONTROLLER_FAULT_STATUS {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned32()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u32 => CONTROLLER_FAULT_STATUS);
impl_from!(CONTROLLER_FAULT_STATUS => canopen_std_types::Value, u32);
impl_try_from!(canopen_std_types::Value => CONTROLLER_FAULT_STATUS;
    Error = canopen_std_types::Error);

use std::fmt::Display;

use rsiot::components_config::i2c_master::Operation;
use serde::{Deserialize, Serialize};
use strum::FromRepr;

use crate::{impl_from, impl_try_from};

use super::{ControlWord, Error};

/// Current Algorithm State Register
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, Default, Deserialize, FromRepr, PartialEq, Serialize)]
#[repr(u16)]
pub enum ALGORITHM_STATE {
    #[default]
    Idle = 0x00,
    Isd = 0x01,
    Tristate = 0x02,
    BrakeOnStart = 0x03,
    Ipd = 0x04,
    SlowFirstCycle = 0x05,
    Align = 0x06,
    OpenLoop = 0x07,
    ClosedLoopUnaligned = 0x08,
    ClosedLoopAligned = 0x09,
    ClosedLoopActiveBraking = 0x0A,
    SoftStop = 0x0B,
    RecirculateStop = 0x0C,
    BrakeOnStop = 0x0D,
    Fault = 0x0E,
    MpetMotorStopCheck = 0x0F,
    MpetMotorStopWait = 0x10,
    MpetMotorBrake = 0x11,
    MpetAlgorithmParametersInit = 0x12,
    MpetRlMeasure = 0x13,
    MpetKeMeasure = 0x14,
    MpetStallCurrentMeasure = 0x15,
    MpetTorqueMode = 0x16,
    MpetDone = 0x17,
    MpetFault = 0x18,
}

impl ALGORITHM_STATE {
    /// Offset address
    pub const ADDRESS: u16 = 0x196;

    /// Length in bytes
    pub const LENGTH: usize = 2;

    /// Register name
    pub const NAME: &str = "ALGORITHM_STATE";

    /// Decode raw data from LSB bytes
    pub fn from_le_bytes(raw: &[u8]) -> Result<Self, Error> {
        let Ok(raw) = raw.try_into() else {
            return Err(Error::InvalidLengthForDecode {
                register: Self::NAME,
                current_length: raw.len(),
                expected_length: Self::LENGTH,
            });
        };

        let raw = u16::from_le_bytes(raw);

        Self::from_repr(raw).ok_or(Error::UnknownAlgorithmState(raw))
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

impl Display for ALGORITHM_STATE {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            ALGORITHM_STATE::Idle => "MOTOR_IDLE",
            ALGORITHM_STATE::Isd => "MOTOR_ISD",
            ALGORITHM_STATE::Tristate => "MOTOR_TRISTATE",
            ALGORITHM_STATE::BrakeOnStart => "MOTOR_BRAKE_ON_START",
            ALGORITHM_STATE::Ipd => "MOTOR_IPD",
            ALGORITHM_STATE::SlowFirstCycle => "MOTOR_SLOW_FIRST_CYCLE",
            ALGORITHM_STATE::Align => "MOTOR_ALIGN",
            ALGORITHM_STATE::OpenLoop => "MOTOR_OPEN_LOOP",
            ALGORITHM_STATE::ClosedLoopUnaligned => "MOTOR_CLOSED_LOOP_UNALIGNED",
            ALGORITHM_STATE::ClosedLoopAligned => "MOTOR_CLOSED_LOOP_ALIGNED",
            ALGORITHM_STATE::ClosedLoopActiveBraking => "MOTOR_CLOSED_LOOP_ACTIVE_BRAKING",
            ALGORITHM_STATE::SoftStop => "MOTOR_SOFT_STOP",
            ALGORITHM_STATE::RecirculateStop => "MOTOR_RECIRCULATE_STOP",
            ALGORITHM_STATE::BrakeOnStop => "MOTOR_BRAKE_ON_STOP",
            ALGORITHM_STATE::Fault => "MOTOR_FAULT",
            ALGORITHM_STATE::MpetMotorStopCheck => "MOTOR_MPET_MOTOR_STOP_CHECK",
            ALGORITHM_STATE::MpetMotorStopWait => "MOTOR_MPET_MOTOR_STOP_WAIT",
            ALGORITHM_STATE::MpetMotorBrake => "MOTOR_MPET_MOTOR_BRAKE",
            ALGORITHM_STATE::MpetAlgorithmParametersInit => "MOTOR_MPET_ALGORITHM_PARAMETERS_INIT",
            ALGORITHM_STATE::MpetRlMeasure => "MOTOR_MPET_RL_MEASURE",
            ALGORITHM_STATE::MpetKeMeasure => "MOTOR_MPET_KE_MEASURE",
            ALGORITHM_STATE::MpetStallCurrentMeasure => "MOTOR_MPET_STALL_CURRENT_MEASURE",
            ALGORITHM_STATE::MpetTorqueMode => "MOTOR_MPET_TORQUE_MODE",
            ALGORITHM_STATE::MpetDone => "MOTOR_MPET_DONE",
            ALGORITHM_STATE::MpetFault => "MOTOR_MPET_FAULT",
        };
        write!(f, "{}", str)
    }
}

impl From<ALGORITHM_STATE> for u16 {
    fn from(value: ALGORITHM_STATE) -> Self {
        value as u16
    }
}

impl From<u16> for ALGORITHM_STATE {
    fn from(value: u16) -> Self {
        Self::from_repr(value).unwrap_or(Self::Idle)
    }
}

impl From<ALGORITHM_STATE> for canopen_std_types::Value {
    fn from(value: ALGORITHM_STATE) -> Self {
        canopen_std_types::Value::Unsigned16(value.into())
    }
}

impl TryFrom<canopen_std_types::Value> for ALGORITHM_STATE {
    type Error = canopen_std_types::Error;

    fn try_from(value: canopen_std_types::Value) -> Result<Self, Self::Error> {
        let raw = value.get_unsigned16()?;
        Ok(Self::from(raw))
    }
}

impl_from!(u16 => ALGORITHM_STATE);
impl_from!(ALGORITHM_STATE => u16, canopen_std_types::Value);
impl_try_from!(canopen_std_types::Value => ALGORITHM_STATE;
    Error = canopen_std_types::Error);

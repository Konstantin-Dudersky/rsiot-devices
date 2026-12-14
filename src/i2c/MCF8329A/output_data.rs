use std::fmt::Display;

use serde::{Deserialize, Serialize};

use super::regs;

/// Выходные данные
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct OutputData {
    pub REV_DRIVE_CONFIG: regs::REV_DRIVE_CONFIG,
    pub MOTOR_STARTUP1: regs::MOTOR_STARTUP1,
    pub MOTOR_STARTUP2: regs::MOTOR_STARTUP2,
    pub CLOSED_LOOP1: regs::CLOSED_LOOP1,
    pub PIN_CONFIG: regs::PIN_CONFIG,
    pub PERI_CONFIG1: regs::PERI_CONFIG1,
    pub FAULT_CONFIG1: regs::FAULT_CONFIG1,
    pub FAULT_CONFIG2: regs::FAULT_CONFIG2,
    pub FG_SPEED_FDBK: regs::FG_SPEED_FDBK,
    pub PHASE_CURRENT_A: regs::PHASE_CURRENT_A,
    pub CSA_GAIN_FEEDBACK: regs::CSA_GAIN_FEEDBACK,
}

impl Display for OutputData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "shunt_voltage: mV",)
    }
}

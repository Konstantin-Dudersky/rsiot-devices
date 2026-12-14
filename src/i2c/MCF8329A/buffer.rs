use rsiot::components_config::{i2c_master::I2cAddress, master_device::BufferBound};

use super::{regs, OutputData};

/// Буфер данных
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Buffer {
    /// Конфигурация
    pub config: Config,

    /// Данные для записи
    pub write_data: WriteData,

    /// Прочитанные данные
    pub read_data: ReadData,
}

impl BufferBound for Buffer {}

impl Buffer {
    /// Создать выходные данные
    pub fn output_data(&self) -> OutputData {
        OutputData {
            REV_DRIVE_CONFIG: self.read_data.REV_DRIVE_CONFIG,
            MOTOR_STARTUP1: self.read_data.MOTOR_STARTUP1,
            MOTOR_STARTUP2: self.read_data.MOTOR_STARTUP2,
            CLOSED_LOOP1: self.read_data.CLOSED_LOOP1,
            PIN_CONFIG: self.read_data.PIN_CONFIG,
            PERI_CONFIG1: self.read_data.PERI_CONFIG1,
            FAULT_CONFIG1: self.read_data.FAULT_CONFIG1,
            FAULT_CONFIG2: self.read_data.FAULT_CONFIG2,
            FG_SPEED_FDBK: self.read_data.FG_SPEED_FDBK,
            PHASE_CURRENT_A: self.read_data.PHASE_CURRENT_A,
            CSA_GAIN_FEEDBACK: self.read_data.CSA_GAIN_FEEDBACK,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub address: I2cAddress,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WriteData {
    pub CLOSED_LOOP2: Option<regs::CLOSED_LOOP2>,
    pub CLOSED_LOOP3: Option<regs::CLOSED_LOOP3>,
    pub CLOSED_LOOP4: Option<regs::CLOSED_LOOP4>,
    pub DEVICE_CONFIG1: Option<regs::DEVICE_CONFIG1>,
    pub DEVICE_CONFIG2: Option<regs::DEVICE_CONFIG2>,
    pub GD_CONFIG1: Option<regs::GD_CONFIG1>,
    pub GD_CONFIG2: Option<regs::GD_CONFIG2>,
    pub ALGO_CTRL1: Option<regs::ALGO_CTRL1>,
    pub ALGO_DEBUG1: Option<regs::ALGO_DEBUG1>,
    pub ALGO_DEBUG2: Option<regs::ALGO_DEBUG2>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadData {
    pub ISD_CONFIG: Option<regs::ISD_CONFIG>,
    pub REV_DRIVE_CONFIG: regs::REV_DRIVE_CONFIG,
    pub MOTOR_STARTUP1: regs::MOTOR_STARTUP1,
    pub MOTOR_STARTUP2: regs::MOTOR_STARTUP2,
    pub CLOSED_LOOP1: regs::CLOSED_LOOP1,
    pub CLOSED_LOOP2: Option<regs::CLOSED_LOOP2>,
    pub CLOSED_LOOP3: Option<regs::CLOSED_LOOP3>,
    pub CLOSED_LOOP4: Option<regs::CLOSED_LOOP4>,
    pub PIN_CONFIG: regs::PIN_CONFIG,
    pub DEVICE_CONFIG1: Option<regs::DEVICE_CONFIG1>,
    pub DEVICE_CONFIG2: Option<regs::DEVICE_CONFIG2>,
    pub PERI_CONFIG1: regs::PERI_CONFIG1,
    pub GD_CONFIG1: Option<regs::GD_CONFIG1>,
    pub GD_CONFIG2: Option<regs::GD_CONFIG2>,
    pub FAULT_CONFIG1: regs::FAULT_CONFIG1,
    pub FAULT_CONFIG2: regs::FAULT_CONFIG2,
    pub GATE_DRIVER_FAULT_STATUS: Option<regs::GATE_DRIVER_FAULT_STATUS>,
    pub CONTROLLER_FAULT_STATUS: Option<regs::CONTROLLER_FAULT_STATUS>,
    pub ALGO_STATUS: Option<regs::ALGO_STATUS>,
    pub MTR_PARAMS: Option<regs::MTR_PARAMS>,
    pub ALGO_STATUS_MPET: Option<regs::ALGO_STATUS_MPET>,
    pub ALGO_CTRL1: Option<regs::ALGO_CTRL1>,
    pub ALGO_DEBUG1: Option<regs::ALGO_DEBUG1>,
    pub ALGO_DEBUG2: Option<regs::ALGO_DEBUG2>,
    pub ALGORITHM_STATE: Option<regs::ALGORITHM_STATE>,
    pub FG_SPEED_FDBK: regs::FG_SPEED_FDBK,
    pub BUS_CURRENT: Option<regs::BUS_CURRENT>,
    pub PHASE_CURRENT_A: regs::PHASE_CURRENT_A,
    pub CSA_GAIN_FEEDBACK: regs::CSA_GAIN_FEEDBACK,
    pub VM_VOLTAGE: Option<regs::VM_VOLTAGE>,
}

use rsiot::components_config::master_device::BufferBound;

use super::{regs, OutputData};

/// Буфер данных
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Buffer {
    /// Конфигурация
    pub config: Config,

    /// Данные по умолчанию, записываются при запуске
    pub default_data: DefaultData,

    /// Данные для записи
    pub write_data: WriteData,

    /// Прочитанные данные
    pub read_data: ReadData,
}

impl BufferBound for Buffer {}

impl Buffer {
    /// Создать выходные данные
    pub fn output_data(&self) -> OutputData {
        OutputData {}
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {}

#[allow(missing_docs)]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DefaultData {
    pub GCONG: regs::GCONF,
    pub DRV_CONF: regs::DRV_CONF,
    pub GLOBALSCALER: regs::GLOBALSCALER,
    pub IHOLD_IRUN: regs::IHOLD_IRUN,
    pub TPWMTHRS: regs::TPWMTHRS,
    pub THIGH: regs::THIGH,
    pub VSTART: regs::VSTART,
    pub A1: regs::A1,
    pub V1: regs::V1,
    pub AMAX: regs::AMAX,
    pub VMAX: regs::VMAX,
    pub DMAX: regs::DMAX,
    pub D1: regs::D1,
    pub VSTOP: regs::VSTOP,
    pub TZEROWAIT: regs::TZEROWAIT,
    pub VDCMIN: regs::VDCMIN,
    pub SW_MODE: regs::SW_MODE,
    pub CHOPCONF: regs::CHOPCONF,
    pub PWMCONF: regs::PWMCONF,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WriteData {
    pub GCONF: Option<regs::GCONF>,
    pub GSTAT: Option<regs::GSTAT>,
    pub DRV_CONF: Option<regs::DRV_CONF>,
    pub GLOBALSCALER: Option<regs::GLOBALSCALER>,
    pub IHOLD_IRUN: Option<regs::IHOLD_IRUN>,
    pub TPWMTHRS: Option<regs::TPWMTHRS>,
    pub THIGH: Option<regs::THIGH>,
    pub RAMPMODE: Option<regs::RAMPMODE>,
    pub XACTUAL: Option<regs::XACTUAL>,
    pub VSTART: Option<regs::VSTART>,
    pub A1: Option<regs::A1>,
    pub V1: Option<regs::V1>,
    pub AMAX: Option<regs::AMAX>,
    pub VMAX: Option<regs::VMAX>,
    pub DMAX: Option<regs::DMAX>,
    pub D1: Option<regs::D1>,
    pub VSTOP: Option<regs::VSTOP>,
    pub TZEROWAIT: Option<regs::TZEROWAIT>,
    pub XTARGET: Option<regs::XTARGET>,
    pub VDCMIN: Option<regs::VDCMIN>,
    pub SW_MODE: Option<regs::SW_MODE>,
    pub RAMP_STAT: Option<regs::RAMP_STAT>,
    pub CHOPCONF: Option<regs::CHOPCONF>,
    pub PWMCONF: Option<regs::PWMCONF>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadData {
    pub spi_status: regs::SPI_STATUS,
    pub GSTAT: Option<regs::GSTAT>,
    pub IOIN: Option<regs::IOIN>,
    pub OFFSET_READ: Option<regs::OFFSET_READ>,
    pub TSTEP: Option<regs::TSTEP>,
    pub XACTUAL: Option<regs::XACTUAL>,
    pub VACTUAL: Option<regs::VACTUAL>,
    pub RAMP_STAT: Option<regs::RAMP_STAT>,
    pub XLATCH: Option<regs::XLATCH>,
    pub DRV_STATUS: Option<regs::DRV_STATUS>,
    pub PWM_SCALE: Option<regs::PWM_SCALE>,
    pub PWM_AUTO: Option<regs::PWM_AUTO>,
    pub LOST_STEPS: Option<regs::LOST_STEPS>,
}

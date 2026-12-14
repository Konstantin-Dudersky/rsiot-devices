use rsiot::components_config::{i2c_master::I2cAddress, master_device::BufferBound};

use super::{registers, OutputData};

/// Буфер данных
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Buffer {
    /// Конфигурация
    pub config: Config,

    /// Данные для записи
    pub write_data: WriteData,

    /// Прочитанные данные
    pub read_data: ReadData,

    /// Сохраняемые данные между циклическими запросами
    pub cyclic_request: RequestConfig,
}

impl BufferBound for Buffer {}

impl Buffer {
    /// Создать выходные данные
    pub fn output_data(&self) -> OutputData {
        OutputData {}
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub address: I2cAddress,
    pub data_rate: registers::config::ConfigDr,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WriteData {}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadData {
    pub ain0_ain1: f64,
    pub ain0_ain3: f64,
    pub ain1_ain3: f64,
    pub ain2_ain3: f64,
    pub ain0_gnd: f64,
    pub ain1_gnd: f64,
    pub ain2_gnd: f64,
    pub ain3_gnd: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RequestConfig {
    pub mux_config: Vec<MuxConfig>,
    pub current_index: usize,
    pub conversion_completed: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MuxConfig {
    pub mux: registers::config::ConfigMux,
    pub pga: registers::config::ConfigPga,
}

use rsiot::components_config::{i2c_master::I2cAddress, master_device::BufferBound};

use super::OutputData;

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
            temp_ambient: self.read_data.temp_ambient,
            temp_object1: self.read_data.temp_object1,
            temp_object2: self.read_data.temp_object2,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub address: I2cAddress,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WriteData {}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadData {
    pub temp_ambient: f32,
    pub temp_object1: f32,
    pub temp_object2: f32,
}

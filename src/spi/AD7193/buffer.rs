use rsiot::components_config::master_device::BufferBound;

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

    /// Управление циклическим опросом
    pub cyclic_request: CyclicRequest,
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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WriteData {}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadData {
    pub Ain1Ain2: Option<f64>,
    pub Ain3Ain4: Option<f64>,
    pub Ain5Ain6: Option<f64>,
    pub Ain7Ain8: Option<f64>,
    pub Temperature: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CyclicRequest {
    pub is_wait_conv_result: bool,
    pub channels: Vec<CyclicRequestChannels>,
    pub current_index: usize,
}

impl CyclicRequest {
    /// Получить следующий канал для опроса
    pub fn next_channel(&mut self) {
        self.current_index = (self.current_index + 1) % self.channels.len();
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum CyclicRequestChannels {
    Ain1Ain2,
    Ain3Ain4,
    Ain5Ain6,
    Ain7Ain8,
    #[default]
    Temperature,
}

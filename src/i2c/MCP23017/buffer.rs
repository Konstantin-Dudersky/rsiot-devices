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
        OutputData {}
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub address: I2cAddress,

    pub pin_gpa0: ConfigPin,
    pub pin_gpa1: ConfigPin,
    pub pin_gpa2: ConfigPin,
    pub pin_gpa3: ConfigPin,
    pub pin_gpa4: ConfigPin,
    pub pin_gpa5: ConfigPin,
    pub pin_gpa6: ConfigPin,
    pub pin_gpa7: ConfigPin,
    pub pin_gpb0: ConfigPin,
    pub pin_gpb1: ConfigPin,
    pub pin_gpb2: ConfigPin,
    pub pin_gpb3: ConfigPin,
    pub pin_gpb4: ConfigPin,
    pub pin_gpb5: ConfigPin,
    pub pin_gpb6: ConfigPin,
    pub pin_gpb7: ConfigPin,
}

/// Конфигурация пина
#[derive(Clone, Debug, PartialEq)]
pub enum ConfigPin {
    /// Режим входа
    Input {
        /// Полярность входа:
        /// - false: прямая полярность
        /// - true: обратная полярность
        direct_polarity: bool,

        /// Режим резистора подтяжки к питанию:
        /// - false: резистор не активен
        /// - true: резистор активен
        pull_up_active: bool,
    },
    /// Режим выхода
    Output,
}
impl Default for ConfigPin {
    fn default() -> Self {
        Self::Input {
            direct_polarity: false,
            pull_up_active: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WriteData {
    pub set_outputs_a: Option<WriteOutput>,
    pub set_outputs_b: Option<WriteOutput>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WriteOutput {
    pub gp0: bool,
    pub gp1: bool,
    pub gp2: bool,
    pub gp3: bool,
    pub gp4: bool,
    pub gp5: bool,
    pub gp6: bool,
    pub gp7: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadData {}

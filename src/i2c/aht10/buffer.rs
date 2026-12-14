use rsiot::components_config::i2c_master::I2cAddress;

use super::BufferBound;

/// Буфер данных
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Buffer {
    /// Адрес датчика на шине I2C
    pub address: I2cAddress,

    /// Температура
    pub temperature: f64,

    /// Влажность
    pub humidity: f64,
}
impl BufferBound for Buffer {}

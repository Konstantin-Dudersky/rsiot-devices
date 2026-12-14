use std::fmt::Display;

use serde::{Deserialize, Serialize};

/// Выходные данные
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct OutputData {
    /// Ускорение вдоль оси X
    pub accel_x: f64,

    /// Ускорение вдоль оси Y
    pub accel_y: f64,

    /// Ускорение вдоль оси Z
    pub accel_z: f64,

    /// Угловая скорость вокруг оси Х
    pub gyro_x: f64,

    /// Угловая скорость вокруг оси Y
    pub gyro_y: f64,

    /// Угловая скорость вокруг оси Z
    pub gyro_z: f64,

    /// Угол тангажа
    pub pitch: f64,

    /// Угол крена
    pub roll: f64,

    /// Угол рыскания
    pub yaw: f64,

    /// Температура
    pub temperature: f64,
}

impl Display for OutputData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "shunt_voltage: mV",)
    }
}

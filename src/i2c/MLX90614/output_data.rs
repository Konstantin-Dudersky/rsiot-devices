use std::fmt::Display;

use serde::{Deserialize, Serialize};

/// Выходные данные
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct OutputData {
    /// Наружная температура
    pub temp_ambient: f32,

    /// Температура объекта 1
    pub temp_object1: f32,

    /// Температура объекта 2
    pub temp_object2: f32,
}

impl Display for OutputData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "shunt_voltage: mV",)
    }
}

use serde::{Deserialize, Serialize};

/// Данные датчика AS5600
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct OutputData {
    /// Угол
    pub angle_raw: f64,

    /// Угол
    pub angle: f64,

    /// Автоматическое усиление (AGC)
    pub agc: u8,

    /// Сила магнитного поля
    pub magnitude: u16,

    /// Магнит
    pub status_magnet_detected: bool,

    /// Магнит слишком сильный
    pub status_magnet_too_strong: bool,

    /// Магнит слишком слабый
    pub status_magnet_too_weak: bool,
}

use bitvec::{order::Lsb0, view::BitView};
use serde::{Deserialize, Serialize};

/// Status flags transmitted with each SPI access
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct SPI_STATUS {
    /// Signals stop right switch status (motion controller only)
    pub status_stop_r: bool,

    /// Signals stop left switch status (motion controller only)
    pub status_stop_l: bool,

    /// Signals target position reached (motion controller only)
    pub position_reached: bool,

    /// Signals target velocity reached (motion controller only)
    pub velocity_reached: bool,

    /// Signals motor stand still
    pub standstill: bool,

    /// Signals StallGuard flag active
    pub sg2: bool,

    /// Signals driver error
    pub driver_error: bool,

    /// Signals, that a reset has occurred
    pub reset_flag: bool,
}

impl From<u8> for SPI_STATUS {
    fn from(value: u8) -> Self {
        let bits = value.view_bits::<Lsb0>();

        Self {
            status_stop_r: bits[7],
            status_stop_l: bits[6],
            position_reached: bits[5],
            velocity_reached: bits[4],
            standstill: bits[3],
            sg2: bits[2],
            driver_error: bits[1],
            reset_flag: bits[0],
        }
    }
}

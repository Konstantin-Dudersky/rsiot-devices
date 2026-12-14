use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};
use tracing::warn;

use super::{SPI_STATUS, WRITE_OFFSET};

/// 0x35 - RAMP_STAT – ramp and reference switch status register
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct RAMP_STAT {
    /// 1: Signals an active StallGuard2 input from the CoolStep driver or from the DcStep unit, if
    /// enabled.
    pub status_sg: bool,

    /// 1: Signals that the automatic ramp required moving back in the opposite direction, e.g., due
    /// to on-the-fly parameter change (Write ‘1’ to clear)
    pub second_move: bool,

    /// 1: Signals, that TZEROWAIT is active after a motor stop. During this time, the motor is in
    /// standstill.
    pub t_zerowait_active: bool,

    /// 1: Signals, that the actual velocity is 0.
    pub vzero: bool,

    /// 1: Signals, that the target position is reached. This flag becomes set while XACTUAL and
    /// XTARGET match.
    pub position_reached: bool,

    /// 1: Signals, that the target velocity is reached. This flag becomes set while VACTUAL and
    /// VMAX match.
    pub velocity_reached: bool,

    /// 1: Signals, that the target position has been reached (position_reached becoming active).
    pub event_pos_reached: bool,

    /// 1: Signals an active StallGuard2 stop event
    pub event_stop_sg: bool,

    /// 1: Signals an active stop right condition due to stop switch.
    pub event_stop_r: bool,

    /// 1: Signals an active stop left condition due to stop switch.
    pub event_stop_l: bool,

    /// 1: Latch right ready
    pub status_latch_r: bool,

    /// 1: Latch left ready
    pub status_latch_l: bool,

    /// Reference switch right status (1=active)
    pub status_stop_r: bool,

    /// Reference switch left status (1=active)
    pub status_stop_l: bool,
}

impl RAMP_STAT {
    /// Addess
    pub const ADDRESS: u8 = 0x35;

    /// Команды SPI для чтения значения
    pub fn ops_read() -> [Operation; 2] {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS);

        req.swap(0, 4);
        req.swap(1, 3);

        [Operation::Write(req), Operation::Read { read_size: 5 }]
    }

    /// Команды SPI для записи значения
    pub fn op_write(self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);

        let v: u16 = self.into();
        bits[0..=12].store_le(v);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }

    /// Преобразование байт, полученных по SPI
    pub fn from_me_bytes(bytes: &[u8]) -> (Self, SPI_STATUS) {
        if bytes.len() != 5 {
            warn!("Incorrect length");
        }
        let req = [bytes[4], bytes[3], bytes[2], bytes[1], bytes[0]];
        let bits = req.view_bits::<Lsb0>();

        let ramp_stat: u16 = bits[0..=12].load_le();
        let ramp_stat = ramp_stat.into();

        let spi_status: u8 = bits[32..=39].load_le();
        let spi_status = spi_status.into();

        (ramp_stat, spi_status)
    }
}

impl From<&RAMP_STAT> for u16 {
    fn from(value: &RAMP_STAT) -> Self {
        let mut raw = 0_u16;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits.set(13, value.status_sg);
        bits.set(12, value.second_move);
        bits.set(11, value.t_zerowait_active);
        bits.set(10, value.vzero);
        bits.set(9, value.position_reached);
        bits.set(8, value.velocity_reached);
        bits.set(7, value.event_pos_reached);
        bits.set(6, value.event_stop_sg);
        bits.set(5, value.event_stop_r);
        bits.set(4, value.event_stop_l);
        bits.set(3, value.status_latch_r);
        bits.set(2, value.status_latch_l);
        bits.set(1, value.status_stop_r);
        bits.set(0, value.status_stop_l);

        raw
    }
}

impl From<RAMP_STAT> for u16 {
    fn from(value: RAMP_STAT) -> Self {
        Self::from(&value)
    }
}

impl From<u16> for RAMP_STAT {
    fn from(value: u16) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            status_sg: bits[13],
            second_move: bits[12],
            t_zerowait_active: bits[11],
            vzero: bits[10],
            position_reached: bits[9],
            velocity_reached: bits[8],
            event_pos_reached: bits[7],
            event_stop_sg: bits[6],
            event_stop_r: bits[5],
            event_stop_l: bits[4],
            status_latch_r: bits[3],
            status_latch_l: bits[2],
            status_stop_r: bits[1],
            status_stop_l: bits[0],
        }
    }
}

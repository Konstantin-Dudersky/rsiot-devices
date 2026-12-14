use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x34 - Reference Switch & StallGuard2 Event Configuration Register
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct SW_MODE {
    /// 0: Hard stop. 1: Soft stop
    pub en_softstop: bool,

    /// 1: Enable stop by StallGuard2 (also available in DcStep mode). Disable to release motor
    /// after stop event. Program TCOOLTHRS for velocity threshold.
    pub sg_stop: bool,

    /// 1: Latch encoder position to ENC_LATCH upon reference switch event.
    pub en_latch_encoder: bool,

    /// 1: Activates latching of the position to XLATCH upon an inactive going edge on the right
    /// reference switch input REFR. The active level is defined by pol_stop_r.
    pub latch_r_inactive: bool,

    /// 1: Activates latching of the position to XLATCH upon an active going edge on the right
    /// reference switch input REFR.
    pub latch_r_active: bool,

    /// 1: Activates latching of the position to XLATCH upon an inactive going edge on the left
    /// reference switch input REFL. The active level is defined by pol_stop_l.
    pub latch_l_inactive: bool,

    /// 1: Activates latching of the position to XLATCH upon an active going edge on the left
    /// reference switch input REFL.
    pub latch_l_active: bool,

    /// 1: Swap the left and the right reference switch input REFL and REFR
    pub swap_lr: bool,

    /// Sets the active polarity of the right reference switch input:
    /// - 0=non-inverted, high active: a high level on REFR stops the motor
    /// - 1=inverted, low active: a low level on REFR stops the motor
    pub pol_stop_r: bool,

    /// Sets the active polarity of the left reference switch input
    /// - 0=non-inverted, high active: a high level on REFL stops the motor
    /// - 1=inverted, low active: a low level on REFL stops the motor
    pub pol_stop_l: bool,

    /// 1: Enables automatic motor stop during active right reference switch input
    pub stop_r_enable: bool,

    /// 1: Enables automatic motor stop during active left reference switch input
    pub stop_l_enable: bool,
}

impl SW_MODE {
    /// Addess
    pub const ADDRESS: u8 = 0x34;

    /// Команды SPI для записи значения
    pub fn op_write(&self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);

        let self_u32: u16 = self.into();
        bits[0..=10].store_le(self_u32);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }

    /// Команды SPI для чтения значения
    pub fn ops_read() -> [Operation; 2] {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS);

        req.swap(0, 4);
        req.swap(1, 3);

        [Operation::Write(req), Operation::Read { read_size: 5 }]
    }
}

impl From<&SW_MODE> for u16 {
    fn from(value: &SW_MODE) -> Self {
        let mut raw = 0_u16;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits.set(11, value.en_softstop);
        bits.set(10, value.sg_stop);
        bits.set(9, value.en_latch_encoder);
        bits.set(8, value.latch_r_inactive);
        bits.set(7, value.latch_r_active);
        bits.set(6, value.latch_l_inactive);
        bits.set(5, value.latch_l_active);
        bits.set(4, value.swap_lr);
        bits.set(3, value.pol_stop_r);
        bits.set(2, value.pol_stop_l);
        bits.set(1, value.stop_r_enable);
        bits.set(0, value.stop_l_enable);

        raw
    }
}

impl From<SW_MODE> for u16 {
    fn from(value: SW_MODE) -> Self {
        Self::from(&value)
    }
}

impl From<u16> for SW_MODE {
    fn from(value: u16) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            en_softstop: bits[11],
            sg_stop: bits[10],
            en_latch_encoder: bits[9],
            latch_r_inactive: bits[8],
            latch_r_active: bits[7],
            latch_l_inactive: bits[6],
            latch_l_active: bits[5],
            swap_lr: bits[4],
            pol_stop_r: bits[3],
            pol_stop_l: bits[2],
            stop_r_enable: bits[1],
            stop_l_enable: bits[0],
        }
    }
}

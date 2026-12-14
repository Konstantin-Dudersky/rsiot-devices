use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x6C - Chopper configuration
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct CHOPCONF {
    /// short to supply protection disable (true = disabled)
    pub diss2vs: bool,

    /// short to GND protection disable (true = disabled)
    pub diss2g: bool,

    /// enable double edge step pulses
    pub dedge: bool,

    /// interpolation to 256 microsteps
    pub intpol: bool,

    /// micro step resolution
    ///
    /// - 0 = 256
    /// - 1 = 128
    /// - 2 = 64
    /// - 3 = 32
    /// - 4 = 16
    /// - 5 = 8
    /// - 6 = 4
    /// - 7 = 2
    /// - 8 = FULLSTEP
    pub MRES: u8,

    /// passive fast decay time
    pub TPFD: u8,

    /// high velocity chopper mode
    pub vhighchm: bool,

    /// high velocity fullstep selection
    pub vhighfs: bool,

    /// blank time select
    pub TBL: u8,

    /// chopper mode
    pub chm: bool,

    /// fast decay mode
    pub disfdcc: bool,

    /// hysteresis low value (chm=0) / sine wave offset (chm=1)
    pub HEND_OFFSET: u8,

    /// hysteresis start value added to HEND (chm=0) / fast decay time setting (chm=1)
    pub HSTRT_TFD: u8,

    /// Off time setting controls duration of slow decay phase
    pub TOFF: u8,
}

impl CHOPCONF {
    /// Addess
    pub const ADDRESS: u8 = 0x6C;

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
    pub fn op_write(&self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);
        bits.set(31, self.diss2vs);
        bits.set(30, self.diss2g);
        bits.set(29, self.dedge);
        bits.set(28, self.intpol);
        bits[24..=27].store_le(self.MRES);
        bits[20..=23].store_le(self.TPFD);
        bits.set(19, self.vhighchm);
        bits.set(18, self.vhighfs);
        bits[15..=16].store_le(self.TBL);
        bits.set(14, self.chm);
        bits.set(12, self.disfdcc);
        bits[7..=10].store_le(self.HEND_OFFSET);
        bits[4..=6].store_le(self.HSTRT_TFD);
        bits[0..=3].store_le(self.TOFF);

        // TODO: TFD

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }
}

impl Default for CHOPCONF {
    fn default() -> Self {
        Self {
            diss2vs: Default::default(),
            diss2g: Default::default(),
            dedge: Default::default(),
            intpol: true,
            MRES: Default::default(),
            TPFD: 4,
            vhighchm: Default::default(),
            vhighfs: Default::default(),
            TBL: 2,
            chm: Default::default(),
            disfdcc: Default::default(),
            HEND_OFFSET: 2,
            HSTRT_TFD: 5,
            TOFF: 3,
        }
    }
}

impl From<&CHOPCONF> for u32 {
    fn from(value: &CHOPCONF) -> Self {
        let mut v: u32 = 0;
        let bits = v.view_bits_mut::<Lsb0>();

        bits.set(31, value.diss2vs);
        bits.set(30, value.diss2g);
        bits.set(29, value.dedge);
        bits.set(28, value.intpol);
        bits[24..=27].store_le(value.MRES);
        bits[20..=23].store_le(value.TPFD);
        bits.set(19, value.vhighchm);
        bits.set(18, value.vhighfs);
        bits[15..=16].store_le(value.TBL);
        bits.set(14, value.chm);
        bits.set(12, value.disfdcc);
        bits[7..=10].store_le(value.HEND_OFFSET);
        bits[4..=6].store_le(value.HSTRT_TFD);
        bits[0..=3].store_le(value.TOFF);

        v
    }
}

impl From<CHOPCONF> for u32 {
    fn from(value: CHOPCONF) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for CHOPCONF {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();

        // TODO - не хватает одного бита в TFD

        Self {
            diss2vs: bits[31],
            diss2g: bits[30],
            dedge: bits[29],
            intpol: bits[28],
            MRES: bits[24..=27].load_le(),
            TPFD: bits[20..=23].load_le(),
            vhighchm: bits[19],
            vhighfs: bits[18],
            TBL: bits[15..=16].load_le(),
            chm: bits[14],
            disfdcc: bits[12],
            HEND_OFFSET: bits[7..=10].load_le(),
            HSTRT_TFD: bits[4..=6].load_le(),
            TOFF: bits[0..=3].load_le(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_default() {
        let left = CHOPCONF::default().op_write();
        let right = Operation::Write(vec![0xEC, 0x10, 0x41, 0x01, 0x50]);
        assert_eq!(left, right)
    }
}

use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x0A - DRV_CONF
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct DRV_CONF {
    /// Break-Before make delay
    pub BBMTIME: u8,

    /// Digital BBM time in clock cycles
    pub BBMCLKS: u8,

    /// Selection of over temperature level for bridge disable
    pub OTSELECT: u8,

    /// Selection of gate driver current
    pub DRVSTRENGTH: u8,

    /// Filter time constant of sense amplifier to suppress ringing and coupling from second coil operation
    pub FILT_ISENSE: u8,
}

impl DRV_CONF {
    /// Addess
    pub const ADDRESS: u8 = 0x0A;

    /// Команды SPI для записи значения
    pub fn op_write(&self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);

        let self_u32: u32 = self.into();
        bits[0..=31].store_le(self_u32);

        // bits[0..=4].store_le(self.BBMTIME);
        // bits[8..=11].store_le(self.BBMCLKS);
        // bits[16..=17].store_le(self.OTSELECT);
        // bits[18..=19].store_le(self.DRVSTRENGTH);
        // bits[20..=21].store_le(self.FILT_ISENSE);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }
}

impl Default for DRV_CONF {
    fn default() -> Self {
        Self {
            BBMTIME: 0,
            BBMCLKS: 2,
            OTSELECT: 0,
            DRVSTRENGTH: 0,
            FILT_ISENSE: 0,
        }
    }
}

impl From<&DRV_CONF> for u32 {
    fn from(value: &DRV_CONF) -> Self {
        let mut v: u32 = 0;
        let bits = v.view_bits_mut::<Lsb0>();

        bits[0..=4].store_le(value.BBMTIME);
        bits[8..=11].store_le(value.BBMCLKS);
        bits[16..=17].store_le(value.OTSELECT);
        bits[18..=19].store_le(value.DRVSTRENGTH);
        bits[20..=21].store_le(value.FILT_ISENSE);

        v
    }
}

impl From<DRV_CONF> for u32 {
    fn from(value: DRV_CONF) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for DRV_CONF {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            BBMTIME: bits[0..=4].load_le(),
            BBMCLKS: bits[8..=11].load_le(),
            OTSELECT: bits[16..=17].load_le(),
            DRVSTRENGTH: bits[18..=19].load_le(),
            FILT_ISENSE: bits[20..=21].load_le(),
        }
    }
}

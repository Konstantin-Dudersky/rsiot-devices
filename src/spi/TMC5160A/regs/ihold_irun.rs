use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x10 - Driver current control
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct IHOLD_IRUN {
    /// Standstill current (0=1/32…31=32/32)
    pub IHOLD: u8,

    /// Motor run current (0=1/32…31=32/32)
    pub IRUN: u8,

    /// Controls the number of clock cycles for motor power down after a motion as soon as
    /// standstill is detected
    pub IHOLDDELAY: u8,
}

impl IHOLD_IRUN {
    /// Addess
    pub const ADDRESS: u8 = 0x10;

    /// Команды SPI для записи значения
    pub fn op_write(&self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);

        let v: u32 = self.into();
        bits[0..=31].store_le(v);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }
}

impl Default for IHOLD_IRUN {
    fn default() -> Self {
        Self {
            IHOLD: 10,
            IRUN: 31,
            IHOLDDELAY: 6,
        }
    }
}

impl From<&IHOLD_IRUN> for u32 {
    fn from(value: &IHOLD_IRUN) -> Self {
        let mut v: u32 = 0;
        let bits = v.view_bits_mut::<Lsb0>();

        bits[0..=4].store_le(value.IHOLD);
        bits[8..=12].store_le(value.IRUN);
        bits[16..=19].store_le(value.IHOLDDELAY);

        v
    }
}

impl From<IHOLD_IRUN> for u32 {
    fn from(value: IHOLD_IRUN) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for IHOLD_IRUN {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            IHOLD: bits[0..=4].load_le(),
            IRUN: bits[8..=12].load_le(),
            IHOLDDELAY: bits[16..=19].load_le(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_request_write() {
        let ihold_run = IHOLD_IRUN {
            IHOLD: 10,
            IRUN: 31,
            IHOLDDELAY: 6,
        };
        let left = ihold_run.op_write();
        let right = Operation::Write(vec![0x90, 0x00, 0x06, 0x1F, 0x0A]);
        assert_eq!(left, right);
    }
}

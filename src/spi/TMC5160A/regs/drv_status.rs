use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};
use tracing::warn;

use super::SPI_STATUS;

/// 0x6F - Driver current control
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct DRV_STATUS {
    /// standstill indicator
    pub stst: bool,

    /// open load indicator phase B
    pub olb: bool,

    /// open load indicator phase B
    pub ola: bool,

    /// short to ground indicator phase B
    pub s2gb: bool,

    /// short to ground indicator phase A
    pub s2ga: bool,

    /// overtemperature prewarning flag
    pub otpw: bool,

    /// overtemperature flag
    pub ot: bool,

    /// StallGuard2 status
    pub StallGuard: bool,

    /// actual motor current / smart energy current
    pub CS_ACTUAL: u8,

    /// full step active indicator
    pub fsactive: bool,

    /// StealthChop indicator
    pub stealth: bool,

    /// short to supply indicator phase B
    pub s2vsb: bool,

    /// short to supply indicator phase A
    pub s2vsa: bool,

    /// StallGuard2 result
    pub SG_RESULT: u16,
}

impl DRV_STATUS {
    /// Addess
    pub const ADDRESS: u8 = 0x6F;

    /// Name
    pub const NAME: &str = "DRV_STATUS";

    /// Команды SPI для чтения значения
    pub fn ops_read() -> [Operation; 2] {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS);

        req.swap(0, 4);
        req.swap(1, 3);

        [Operation::Write(req), Operation::Read { read_size: 5 }]
    }

    /// Преобразование байт, полученных по SPI
    pub fn from_me_bytes(bytes: &[u8]) -> (Self, SPI_STATUS) {
        if bytes.len() != 5 {
            warn!("Incorrect length");
        }
        let req = [bytes[4], bytes[3], bytes[2], bytes[1], bytes[0]];
        let bits = req.view_bits::<Lsb0>();

        let drv_status: u32 = bits[0..=31].load_le();
        let drv_status = drv_status.into();

        let spi_status: u8 = bits[32..=39].load_le();
        let spi_status = spi_status.into();

        (drv_status, spi_status)
    }
}

impl From<&DRV_STATUS> for u32 {
    fn from(value: &DRV_STATUS) -> Self {
        let mut raw = 0_u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits.set(31, value.stst);
        bits.set(30, value.olb);
        bits.set(29, value.ola);
        bits.set(28, value.s2gb);
        bits.set(27, value.s2ga);
        bits.set(26, value.otpw);
        bits.set(25, value.ot);
        bits.set(24, value.StallGuard);
        bits[16..=20].store_le(value.CS_ACTUAL);
        bits.set(14, value.stealth);
        bits.set(13, value.s2vsb);
        bits.set(12, value.s2vsa);
        bits[0..=9].store_le(value.SG_RESULT);

        raw
    }
}

impl From<DRV_STATUS> for u32 {
    fn from(value: DRV_STATUS) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for DRV_STATUS {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            stst: bits[31],
            olb: bits[30],
            ola: bits[29],
            s2gb: bits[28],
            s2ga: bits[27],
            otpw: bits[26],
            ot: bits[25],
            StallGuard: bits[24],
            CS_ACTUAL: bits[16..=20].load_le(),
            fsactive: bits[15],
            stealth: bits[14],
            s2vsb: bits[13],
            s2vsa: bits[12],
            SG_RESULT: bits[0..=9].load_le(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_read() {
        let left = DRV_STATUS::ops_read();
        let right = [
            Operation::Write(vec![0x6F, 0x00, 0x00, 0x00, 0x00]),
            Operation::Read { read_size: 5 },
        ];
        assert_eq!(left, right);
    }
}

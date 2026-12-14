use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};
use tracing::warn;

/// 0x04 - IOIN – Reads the state of all input pins available
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct IOIN {
    /// REFL_STEP
    pub REFL_STEP: bool,

    /// REFR_DIR
    pub REFR_DIR: bool,

    /// ENCB_DCEN_CFG4
    pub ENCB_DCEN_CFG4: bool,

    /// ENCA_DCIN_CFG5
    pub ENCA_DCIN_CFG5: bool,

    /// DRV_ENN
    pub DRV_ENN: bool,

    /// ENC_N_DCO_CFG6
    pub ENC_N_DCO_CFG6: bool,

    /// SD_MODE
    pub SD_MODE: bool,

    /// SWCOMP_IN
    pub SWCOMP_IN: bool,

    /// 0x30=first version of the IC
    pub VERSION: u8,
}

impl IOIN {
    /// Addess
    pub const ADDRESS: u8 = 0x04;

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
    pub fn from_me_bytes(bytes: &[u8]) -> Self {
        if bytes.len() != 5 {
            warn!("Incorrect length");
        }
        let req = [bytes[4], bytes[3], bytes[2], bytes[1], bytes[0]];
        let bits = req.view_bits::<Lsb0>();

        let v: u32 = bits[0..=31].load_le();
        v.into()
    }
}

impl From<&IOIN> for u32 {
    fn from(value: &IOIN) -> Self {
        let mut raw = 0_u32;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits.set(0, value.REFL_STEP);
        bits.set(1, value.REFR_DIR);
        bits.set(2, value.ENCB_DCEN_CFG4);
        bits.set(3, value.ENCA_DCIN_CFG5);
        bits.set(4, value.DRV_ENN);
        bits.set(5, value.ENC_N_DCO_CFG6);
        bits.set(6, value.SD_MODE);
        bits.set(7, value.SWCOMP_IN);
        bits[24..=31].store_le(value.VERSION);

        raw
    }
}

impl From<IOIN> for u32 {
    fn from(value: IOIN) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for IOIN {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();

        Self {
            REFL_STEP: bits[0],
            REFR_DIR: bits[1],
            ENCB_DCEN_CFG4: bits[2],
            ENCA_DCIN_CFG5: bits[3],
            DRV_ENN: bits[4],
            ENC_N_DCO_CFG6: bits[5],
            SD_MODE: bits[6],
            SWCOMP_IN: bits[7],
            VERSION: bits[24..=31].load_le(),
        }
    }
}

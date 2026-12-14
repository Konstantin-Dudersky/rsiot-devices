use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};
use tracing::warn;

use super::WRITE_OFFSET;

/// 0x01 - GSTAT – Global status flags
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct GSTAT {
    /// Indicates that the IC has been reset
    pub reset: bool,

    /// Indicates, that the driver has been shut down due to overtemperature or short circuit
    /// detection
    pub drv_err: bool,

    /// Indicates an undervoltage on the charge pump
    pub uv_cp: bool,
}

impl GSTAT {
    /// Addess
    pub const ADDRESS: u8 = 0x01;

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

        let v: u8 = self.into();
        bits[0..=7].store_le(v);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }

    /// Преобразование байт, полученных по SPI
    pub fn from_me_bytes(bytes: &[u8]) -> Self {
        if bytes.len() != 5 {
            warn!("Incorrect length");
        }
        let req = [bytes[4], bytes[3], bytes[2], bytes[1], bytes[0]];
        let bits = req.view_bits::<Lsb0>();

        Self {
            reset: bits[0],
            drv_err: bits[1],
            uv_cp: bits[2],
        }
    }
}

impl From<&GSTAT> for u8 {
    fn from(value: &GSTAT) -> Self {
        let mut raw = 0_u8;
        let bits = raw.view_bits_mut::<Lsb0>();

        bits.set(0, value.reset);
        bits.set(1, value.drv_err);
        bits.set(2, value.uv_cp);

        raw
    }
}

impl From<GSTAT> for u8 {
    fn from(value: GSTAT) -> Self {
        Self::from(&value)
    }
}

impl From<u8> for GSTAT {
    fn from(value: u8) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            reset: bits[0],
            drv_err: bits[1],
            uv_cp: bits[2],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_read() {
        let left = GSTAT::ops_read();
        let right = [
            Operation::Write(vec![0x01, 0x00, 0x00, 0x00, 0x00]),
            Operation::Read { read_size: 5 },
        ];
        assert_eq!(left, right);
    }
}

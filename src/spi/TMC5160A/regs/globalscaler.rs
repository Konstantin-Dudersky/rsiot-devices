use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x0B - Global scaling of Motor current
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct GLOBALSCALER {
    /// Global scaling of Motor current
    pub scaling: u8,
}

impl GLOBALSCALER {
    /// Addess
    pub const ADDRESS: u8 = 0x0B;

    /// Name
    pub const NAME: &str = "GLOBALSCALER";

    /// Команды SPI для записи значения
    pub fn op_write(self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);

        bits[0..=7].store_le(self.scaling);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }
}

impl From<&GLOBALSCALER> for u8 {
    fn from(value: &GLOBALSCALER) -> Self {
        value.scaling
    }
}

impl From<GLOBALSCALER> for u8 {
    fn from(value: GLOBALSCALER) -> Self {
        Self::from(&value)
    }
}

impl From<u8> for GLOBALSCALER {
    fn from(value: u8) -> Self {
        Self { scaling: value }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_read() {
        let left = GLOBALSCALER { scaling: 77 }.op_write();
        let right = Operation::Write(vec![0x8B, 0x00, 0x00, 0x00, 0x4D]);
        assert_eq!(left, right);
    }
}

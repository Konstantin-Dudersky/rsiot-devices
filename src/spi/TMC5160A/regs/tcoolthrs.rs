use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;

use super::WRITE_OFFSET;

/// 0x13 - TPWMTHRS
pub struct TCOOLTHRS {
    pub value: u32,
}

impl TCOOLTHRS {
    /// Addess
    pub const ADDRESS: u8 = 0x14;

    /// Команды SPI для записи значения
    pub fn op_write(&self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);
        bits[0..=19].store_le(self.value);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }
}

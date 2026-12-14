use bitvec::{order::Lsb0, view::BitView};
use rsiot::components_config::i2c_master::Operation;

/// Direction register
///
/// - 0 - output
/// - 1 - input
pub struct GPIO {
    /// - true: side A
    /// - false: side B
    pub side_a: bool,

    pub gp0: bool,
    pub gp1: bool,
    pub gp2: bool,
    pub gp3: bool,
    pub gp4: bool,
    pub gp5: bool,
    pub gp6: bool,
    pub gp7: bool,
}

impl GPIO {
    pub const ADDRESS_SIDE_A: u8 = 0x12;
    pub const ADDRESS_SIDE_B: u8 = 0x13;

    pub fn op_write(self) -> Operation {
        let mut content = 0_u8;
        let bits = content.view_bits_mut::<Lsb0>();

        bits.set(0, self.gp0);
        bits.set(1, self.gp1);
        bits.set(2, self.gp2);
        bits.set(3, self.gp3);
        bits.set(4, self.gp4);
        bits.set(5, self.gp5);
        bits.set(6, self.gp6);
        bits.set(7, self.gp7);

        let write_data = vec![
            if self.side_a {
                GPIO::ADDRESS_SIDE_A
            } else {
                GPIO::ADDRESS_SIDE_B
            },
            content,
        ];

        Operation::Write { write_data }
    }
}

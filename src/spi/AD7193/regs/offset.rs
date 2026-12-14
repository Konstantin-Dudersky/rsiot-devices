use bitvec::prelude::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reg {
    pub data: u32,
}
impl Reg {
    pub fn decode(bytes: &[u8]) -> Self {
        let bits = bytes.view_bits::<Msb0>();
        let value = bits.load_be::<u32>();

        Self { data: value }
    }
}

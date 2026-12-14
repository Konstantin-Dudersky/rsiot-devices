use bitvec::prelude::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reg {
    pub data: u32,
    pub status: super::status::Reg,
}
impl Reg {
    pub fn decode(bytes: &[u8]) -> Self {
        let bits = bytes.view_bits::<Msb0>();

        let data = bits[..24].load_be::<u32>();

        let status = super::status::Reg::decode(bytes[3], &super::configuration::Pseudo::Disabled);

        Self { data, status }
    }
}

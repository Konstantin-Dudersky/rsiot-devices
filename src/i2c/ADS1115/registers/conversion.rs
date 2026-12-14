pub struct Conversion {
    pub raw_data: i16,
}

impl Conversion {
    pub fn decode(byte_1: u8, byte_0: u8) -> Self {
        let raw_data = i16::from_be_bytes([byte_1, byte_0]);

        Self { raw_data }
    }
}

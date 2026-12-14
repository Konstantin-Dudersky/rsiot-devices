pub mod config;
pub mod conversion;

pub enum RegisterPointer {
    Conversion,
    Config,
    LowThreshold,
    HighThreshold,
}
impl From<RegisterPointer> for u8 {
    fn from(pointer: RegisterPointer) -> Self {
        match pointer {
            RegisterPointer::Conversion => 0x00,
            RegisterPointer::Config => 0x01,
            RegisterPointer::LowThreshold => 0x02,
            RegisterPointer::HighThreshold => 0x03,
        }
    }
}

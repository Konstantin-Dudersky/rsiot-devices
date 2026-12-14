use bitvec::{order::Msb0, view::BitView};

const RW: usize = 1;
const RS2: usize = 2;
const RS1: usize = 3;
const RS0: usize = 4;

pub struct Reg {
    pub read_write: ReadWrite,
    pub reg_address: RegAddress,
}

impl Reg {
    pub fn encode(&self) -> u8 {
        let mut bytes: u8 = 0;
        let bits = bytes.view_bits_mut::<Msb0>();

        bits.set(RW, self.read_write.encode());

        let reg_address = self.reg_address.encode();
        bits.set(RS2, reg_address[0]);
        bits.set(RS1, reg_address[1]);
        bits.set(RS0, reg_address[2]);

        bytes
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum ReadWrite {
    #[default]
    Read,
    Write,
}
impl ReadWrite {
    pub fn encode(&self) -> bool {
        match self {
            ReadWrite::Write => false,
            ReadWrite::Read => true,
        }
    }
}

/// Register address bits
#[derive(Clone, Debug, Default, PartialEq)]
pub enum RegAddress {
    #[default]
    Status,
    Mode,
    Configuration,
    Data,
    Id,
    Gpocon,
    Offset,
    FullScale,
}
impl RegAddress {
    pub fn encode(&self) -> [bool; 3] {
        match self {
            RegAddress::Status => [false, false, false],
            RegAddress::Mode => [false, false, true],
            RegAddress::Configuration => [false, true, false],
            RegAddress::Data => [false, true, true],
            RegAddress::Id => [true, false, false],
            RegAddress::Gpocon => [true, false, true],
            RegAddress::Offset => [true, true, false],
            RegAddress::FullScale => [true, true, true],
        }
    }
}

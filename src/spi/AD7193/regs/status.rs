use bitvec::{order::Msb0, view::BitView};
use tracing::warn;

const RDY: usize = 0;
const ERR: usize = 1;
const NOREF: usize = 2;
const PARITY: usize = 3;
const CHD3: usize = 4;
const CHD2: usize = 5;
const CHD1: usize = 6;
const CHD0: usize = 7;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reg {
    pub ready: Ready,
    pub error: Error,
    pub no_reference: NoReference,
    pub parity: Parity,
    pub channel: Channel,
}
impl Reg {
    pub fn decode(bytes: u8, pseudo: &super::configuration::Pseudo) -> Self {
        let bits = bytes.view_bits::<Msb0>();
        Self {
            ready: Ready::decode(bits[RDY]),
            error: Error::decode(bits[ERR]),
            no_reference: NoReference::decode(bits[NOREF]),
            parity: Parity::decode(bits[PARITY]),
            channel: Channel::decode(pseudo, bits[CHD3], bits[CHD2], bits[CHD1], bits[CHD0]),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Ready {
    Ready,
    #[default]
    NotReady,
}
impl Ready {
    pub fn decode(bit: bool) -> Self {
        if bit {
            Self::NotReady
        } else {
            Self::Ready
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Error {
    #[default]
    NoError,
    Error,
}
impl Error {
    pub fn decode(bit: bool) -> Self {
        if bit {
            Self::Error
        } else {
            Self::NoError
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum NoReference {
    #[default]
    ReferenceOk,
    NoReference,
}
impl NoReference {
    pub fn decode(bit: bool) -> Self {
        match bit {
            false => Self::ReferenceOk,
            true => Self::NoReference,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Parity {
    #[default]
    EvenNumberOf1,
    OddNumberOf1,
}
impl Parity {
    pub fn decode(bit: bool) -> Self {
        match bit {
            false => Self::EvenNumberOf1,
            true => Self::OddNumberOf1,
        }
    }
}

#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub enum Channel {
    #[default]
    Ain1Ain2,
    Ain3Ain4,
    Ain5Ain6,
    Ain7Ain8,
    Ain1Aincom,
    Ain2Aincom,
    Ain3Aincom,
    Ain4Aincom,
    Ain5Aincom,
    Ain6Aincom,
    Ain7Aincom,
    Ain8Aincom,
    Temperature,
    Ain2Ain2,
    AincomAincom,
    Unknown,
}
impl Channel {
    pub fn decode(
        pseudo: &super::configuration::Pseudo,
        chd3: bool,
        chd2: bool,
        chd1: bool,
        chd0: bool,
    ) -> Self {
        match pseudo {
            super::configuration::Pseudo::Disabled => match (chd3, chd2, chd1, chd0) {
                (false, false, false, false) => Self::Ain1Ain2,
                (false, false, false, true) => Self::Ain3Ain4,
                (false, false, true, false) => Self::Ain5Ain6,
                (false, false, true, true) => Self::Ain7Ain8,
                (false, true, false, false) => Self::Ain1Ain2,
                (false, true, false, true) => Self::Ain3Ain4,
                (false, true, true, false) => Self::Ain5Ain6,
                (false, true, true, true) => Self::Ain7Ain8,
                (true, false, false, false) => Self::Temperature,
                (true, false, false, true) => Self::Ain2Ain2,
                _ => {
                    warn!(
                        "Unknown channel selection: {:?}, pseudo: {pseudo:?}",
                        (chd3, chd2, chd1, chd0)
                    );
                    Self::Unknown
                }
            },
            super::configuration::Pseudo::Enabled => match (chd3, chd2, chd1, chd0) {
                (false, false, false, false) => Self::Ain1Aincom,
                (false, false, false, true) => Self::Ain2Aincom,
                (false, false, true, false) => Self::Ain3Aincom,
                (false, false, true, true) => Self::Ain4Aincom,
                (false, true, false, false) => Self::Ain5Aincom,
                (false, true, false, true) => Self::Ain6Aincom,
                (false, true, true, false) => Self::Ain7Aincom,
                (false, true, true, true) => Self::Ain8Aincom,
                (true, false, false, false) => Self::Temperature,
                (true, false, false, true) => Self::AincomAincom,

                _ => {
                    warn!(
                        "Unknown channel selection: {:?}, pseudo: {pseudo:?}",
                        (chd3, chd2, chd1, chd0)
                    );
                    Self::Unknown
                }
            },
        }
    }
}

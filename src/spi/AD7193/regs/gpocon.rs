use bitvec::prelude::*;

const BPDSW: usize = 1;
const GP32EN: usize = 2;
const GP10EN: usize = 3;
const P3DAT: usize = 4;
const P2DAT: usize = 5;
const P1DAT: usize = 6;
const P0DAT: usize = 7;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reg {
    pub bpdsw: Bpdsw,
    pub gp10en: GPB10en,
    pub gp32en: GPB32en,
    pub p0_state: PinOutputState,
    pub p1_state: PinOutputState,
    pub p2_state: PinOutputState,
    pub p3_state: PinOutputState,
}
impl Reg {
    pub fn decode(byte: u8) -> Self {
        let bits = byte.view_bits::<Msb0>();

        Self {
            bpdsw: Bpdsw::decode(bits[BPDSW]),
            gp10en: GPB10en::decode(bits[GP10EN]),
            gp32en: GPB32en::decode(bits[GP32EN]),
            p0_state: PinOutputState::decode(bits[P0DAT]),
            p1_state: PinOutputState::decode(bits[P1DAT]),
            p2_state: PinOutputState::decode(bits[P2DAT]),
            p3_state: PinOutputState::decode(bits[P3DAT]),
        }
    }

    pub fn encode(&self) -> u8 {
        let mut bytes: u8 = 0;
        let bits = bytes.view_bits_mut::<Msb0>();

        bits.set(BPDSW, self.bpdsw.encode());

        bits.set(GP32EN, self.gp32en.encode());

        bits.set(GP10EN, self.gp10en.encode());

        bits.set(P0DAT, self.p0_state.encode());

        bits.set(P1DAT, self.p1_state.encode());

        bits.set(P2DAT, self.p2_state.encode());

        bits.set(P3DAT, self.p3_state.encode());

        bytes
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Bpdsw {
    #[default]
    Off,
    On,
}
impl Bpdsw {
    pub fn decode(bit: bool) -> Self {
        match bit {
            false => Self::Off,
            true => Self::On,
        }
    }

    pub fn encode(&self) -> bool {
        match self {
            Bpdsw::Off => false,
            Bpdsw::On => true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum GPB32en {
    #[default]
    Disabled,
    Enabled,
}
impl GPB32en {
    pub fn decode(bit: bool) -> Self {
        match bit {
            false => Self::Disabled,
            true => Self::Enabled,
        }
    }

    pub fn encode(&self) -> bool {
        match self {
            Self::Disabled => false,
            Self::Enabled => true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum GPB10en {
    #[default]
    Disabled,
    Enabled,
}
impl GPB10en {
    pub fn decode(bit: bool) -> Self {
        match bit {
            false => Self::Disabled,
            true => Self::Enabled,
        }
    }

    pub fn encode(&self) -> bool {
        match self {
            Self::Disabled => false,
            Self::Enabled => true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum PinOutputState {
    #[default]
    Off,
    On,
}
impl PinOutputState {
    pub fn decode(bit: bool) -> Self {
        match bit {
            false => Self::Off,
            true => Self::On,
        }
    }

    pub fn encode(&self) -> bool {
        match self {
            Self::Off => false,
            Self::On => true,
        }
    }
}

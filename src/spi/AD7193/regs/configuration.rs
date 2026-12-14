use bitvec::prelude::*;

const CHOP: usize = 0;
const REFSEL: usize = 3;
const PSEUDO: usize = 5;
const SHORT: usize = 6;
const TEMP: usize = 7;
const CH7: usize = 8;
const CH6: usize = 9;
const CH5: usize = 10;
const CH4: usize = 11;
const CH3: usize = 12;
const CH2: usize = 13;
const CH1: usize = 14;
const CH0: usize = 15;
const BURN: usize = 16;
const REFDET: usize = 17;
const BUFFER: usize = 19;
const U_B: usize = 20;
const G2: usize = 21;
const G1: usize = 22;
const G0: usize = 23;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reg {
    pub chop: Chop,
    pub refsel: RefSel,
    pub pseudo: Pseudo,
    pub channel_selected: ChannelSelect,
    pub burn: Burn,
    pub ref_det: RefDet,
    pub buffer: Buffer,
    pub polarity: Polarity,
    pub gain: Gain,
}
impl Reg {
    pub fn decode(bytes: &[u8]) -> Self {
        if bytes.len() != 3 {
            panic!("Invalid bytes length");
        }
        let bits = bytes.view_bits::<Msb0>();

        Self {
            chop: Chop::decode(bits[CHOP]),
            refsel: RefSel::decode(bits[REFSEL]),
            pseudo: Pseudo::decode(bits[PSEUDO]),
            channel_selected: ChannelSelect::decode(&bits[SHORT..=CH0]),
            burn: Burn::decode(bits[BURN]),
            ref_det: RefDet::decode(bits[REFDET]),
            buffer: Buffer::decode(bits[BUFFER]),
            polarity: Polarity::decode(bits[U_B]),
            gain: Gain::decode(bits[G2], bits[G1], bits[G0]),
        }
    }

    pub fn encode(&self) -> [u8; 3] {
        let mut bytes = [0; 3];
        let bits = bytes.view_bits_mut::<Msb0>();

        bits.set(CHOP, self.chop.encode());

        bits.set(REFSEL, self.refsel.encode());

        bits.set(PSEUDO, self.pseudo.encode());

        let channel_selected = self.channel_selected.encode();
        bits.set(SHORT, channel_selected[0]);
        bits.set(TEMP, channel_selected[1]);
        bits.set(CH7, channel_selected[2]);
        bits.set(CH6, channel_selected[3]);
        bits.set(CH5, channel_selected[4]);
        bits.set(CH4, channel_selected[5]);
        bits.set(CH3, channel_selected[6]);
        bits.set(CH2, channel_selected[7]);
        bits.set(CH1, channel_selected[8]);
        bits.set(CH0, channel_selected[9]);

        bits.set(BURN, self.burn.encode());

        bits.set(REFDET, self.ref_det.encode());

        bits.set(BUFFER, self.buffer.encode());

        bits.set(U_B, self.polarity.encode());

        let gain = self.gain.encode();
        bits.set(G2, gain[0]);
        bits.set(G1, gain[1]);
        bits.set(G0, gain[2]);

        bytes
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Chop {
    #[default]
    Disabled,
    Enabled,
}
impl Chop {
    pub fn decode(chop: bool) -> Self {
        match chop {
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
pub enum RefSel {
    #[default]
    RefIn1,
    RefIn2,
}
impl RefSel {
    pub fn decode(chop: bool) -> Self {
        match chop {
            false => Self::RefIn1,
            true => Self::RefIn2,
        }
    }
    pub fn encode(&self) -> bool {
        match self {
            Self::RefIn1 => false,
            Self::RefIn2 => true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Pseudo {
    #[default]
    Disabled,
    Enabled,
}
impl Pseudo {
    pub fn decode(pesudo: bool) -> Self {
        match pesudo {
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

/// Выбор каналов для опроса
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChannelSelect {
    /// Pseudo:
    /// - 0: AIN1 - AIN2
    /// - 1: AIN1 - AINCOM
    pub ch0: bool,

    /// Pseudo:
    /// - 0: AIN3 - AIN4
    /// - 1: AIN2 - AINCOM
    pub ch1: bool,

    /// Pseudo:
    /// - 0: AIN5 - AIN6
    /// - 1: AIN3 - AINCOM
    pub ch2: bool,

    /// Pseudo:
    /// - 0: AIN7 - AIN8
    /// - 1: AIN4 - AINCOM
    pub ch3: bool,

    /// Pseudo:
    /// - 0: AIN1 - AIN2
    /// - 1: AIN5 - AINCOM
    pub ch4: bool,

    /// Pseudo:
    /// - 0: AIN3 - AIN4
    /// - 1: AIN6 - AINCOM
    pub ch5: bool,

    /// Pseudo:
    /// - 0: AIN5 - AIN6
    /// - 1: AIN7 - AINCOM
    pub ch6: bool,

    /// Pseudo:
    /// - 0: AIN7 - AIN8
    /// - 1: AIN8 - AINCOM
    pub ch7: bool,

    /// Temperature sensor
    pub temp: bool,

    /// Pseudo:
    /// - 0: AIN2 - AIN2
    /// - 1: AINCOM - AINCOM
    pub short: bool,
}
impl ChannelSelect {
    /// Декодирование
    pub fn decode(bits: &BitSlice<u8, Msb0>) -> Self {
        Self {
            ch0: bits[9],
            ch1: bits[8],
            ch2: bits[7],
            ch3: bits[6],
            ch4: bits[5],
            ch5: bits[4],
            ch6: bits[3],
            ch7: bits[2],
            temp: bits[1],
            short: bits[0],
        }
    }

    /// Кодирование
    pub fn encode(&self) -> [bool; 10] {
        let mut bits = [false; 10];

        bits[9] = self.ch0;
        bits[8] = self.ch1;
        bits[7] = self.ch2;
        bits[6] = self.ch3;
        bits[5] = self.ch4;
        bits[4] = self.ch5;
        bits[3] = self.ch6;
        bits[2] = self.ch7;
        bits[1] = self.temp;
        bits[0] = self.short;

        bits
    }
}

/// Обнаружение обрыва с помощью встроенных источников тока
///
/// Для активации требуется отключить Chop и включить Buffer
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Burn {
    #[default]
    Disabled,
    Enabled,
}
impl Burn {
    pub fn decode(burn: bool) -> Self {
        match burn {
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
pub enum RefDet {
    #[default]
    Disabled,
    Enabled,
}
impl RefDet {
    pub fn decode(ref_det: bool) -> Self {
        match ref_det {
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
pub enum Buffer {
    #[default]
    Disabled,
    Enabled,
}
impl Buffer {
    pub fn decode(buffer: bool) -> Self {
        match buffer {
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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Polarity {
    #[default]
    Bipolar,
    Unipolar,
}
impl Polarity {
    pub fn decode(u_b: bool) -> Self {
        match u_b {
            false => Self::Bipolar,
            true => Self::Unipolar,
        }
    }
    pub fn encode(&self) -> bool {
        match self {
            Self::Bipolar => false,
            Self::Unipolar => true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Gain {
    Reserved,
    _1,
    _8,
    _16,
    _32,
    _64,
    #[default]
    _128,
}
impl Gain {
    pub fn decode(g2: bool, g1: bool, g0: bool) -> Self {
        match (g2, g1, g0) {
            (false, false, false) => Self::_1,
            (false, false, true) => Self::Reserved,
            (false, true, false) => Self::Reserved,
            (false, true, true) => Self::_8,
            (true, false, false) => Self::_16,
            (true, false, true) => Self::_32,
            (true, true, false) => Self::_64,
            (true, true, true) => Self::_128,
        }
    }

    pub fn encode(&self) -> [bool; 3] {
        match self {
            Self::_1 => [false, false, false],
            Self::Reserved => [false, false, true],
            Self::_8 => [false, true, true],
            Self::_16 => [true, false, false],
            Self::_32 => [true, false, true],
            Self::_64 => [true, true, false],
            Self::_128 => [true, true, true],
        }
    }
}
impl From<Gain> for f64 {
    fn from(value: Gain) -> Self {
        match value {
            Gain::_1 => 1.0,
            Gain::Reserved => f64::INFINITY,
            Gain::_8 => 8.0,
            Gain::_16 => 16.0,
            Gain::_32 => 32.0,
            Gain::_64 => 64.0,
            Gain::_128 => 128.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_channel_selected() {
        let cs = ChannelSelect {
            ch0: true,
            ch1: false,
            ch2: false,
            ch3: false,
            ch4: false,
            ch5: false,
            ch6: false,
            ch7: false,
            temp: false,
            short: false,
        };

        assert_eq!(
            cs.encode(),
            [false, false, false, false, false, false, false, false, false, true]
        )
    }

    #[test]
    fn test1() {
        let conf_register = Reg {
            chop: Chop::Disabled,
            refsel: RefSel::RefIn1,
            pseudo: Pseudo::Disabled,
            channel_selected: ChannelSelect {
                ch0: true,
                ch1: false,
                ch2: false,
                ch3: false,
                ch4: false,
                ch5: false,
                ch6: false,
                ch7: false,
                temp: false,
                short: false,
            },
            burn: Burn::Disabled,
            ref_det: RefDet::Disabled,
            buffer: Buffer::Enabled,
            polarity: Polarity::Bipolar,
            gain: Gain::_128,
        };

        let encode = conf_register.encode();
        println!("Encoded: {encode:x?}");
        assert_eq!(encode, [0x00, 0x01, 0x17]);

        let decode = Reg::decode(&encode);
        assert_eq!(conf_register, decode);
    }
}

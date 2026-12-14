use bitvec::prelude::*;

const MD2: usize = 0;
const MD1: usize = 1;
const MD0: usize = 2;
const DAT_STA: usize = 3;
const CLK1: usize = 4;
const CLK0: usize = 5;
const AVG1: usize = 6;
const AVG0: usize = 7;
const SYNC3: usize = 8;
const ENPAR: usize = 10;
const CLK_DIV: usize = 11;
const SINGLE: usize = 12;
const REJ60: usize = 13;
const FS9: usize = 14;
const FS8: usize = 15;
const FS7: usize = 16;
const FS6: usize = 17;
const FS5: usize = 18;
const FS4: usize = 19;
const FS3: usize = 20;
const FS2: usize = 21;
const FS1: usize = 22;
const FS0: usize = 23;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reg {
    /// Mode
    pub mode: Mode,
    /// 1 = contents of the status register are transmitted along with each data register read
    pub transmit_status: TransmitStatus,
    /// Clock source
    pub clock_source: ClockSource,

    /// Fast settling filter
    pub fast_settling_filter: FastSettlingFilter,

    pub filter: Filter,
    pub parity: Parity,

    pub clock_divide: ClockDivide,

    pub single: Single,
    pub reject60: Reject60,
    pub filter_word: FilterWord,
}
impl Reg {
    pub fn decode(bytes: &[u8]) -> Self {
        if bytes.len() != 3 {
            panic!("Invalid bytes length");
        }
        let bits = bytes.view_bits::<Msb0>();

        Self {
            mode: Mode::decode(bits[MD2], bits[MD1], bits[MD0]),
            transmit_status: TransmitStatus::decode(bits[DAT_STA]),
            clock_source: ClockSource::decode(bits[CLK1], bits[CLK0]),
            fast_settling_filter: FastSettlingFilter::decode(bits[AVG1], bits[AVG0]),
            filter: Filter::decode(bits[SYNC3]),
            parity: Parity::decode(bits[ENPAR]),
            clock_divide: ClockDivide::decode(bits[CLK_DIV]),
            single: Single::decode(bits[SINGLE]),
            reject60: Reject60::decode(bits[REJ60]),
            filter_word: FilterWord::decode(&bits[FS9..=FS0]),
        }
    }
    pub fn encode(&self) -> [u8; 3] {
        let mut bytes = [0; 3];
        let bits = bytes.view_bits_mut::<Msb0>();

        let mode = self.mode.encode();
        bits.set(MD2, mode[0]);
        bits.set(MD1, mode[1]);
        bits.set(MD0, mode[2]);

        bits.set(DAT_STA, self.transmit_status.encode());

        let clock_source = self.clock_source.encode();
        bits.set(CLK1, clock_source[0]);
        bits.set(CLK0, clock_source[1]);

        let fast_settling_filter = self.fast_settling_filter.encode();
        bits.set(AVG1, fast_settling_filter[0]);
        bits.set(AVG0, fast_settling_filter[1]);

        bits.set(SYNC3, self.filter.encode());

        bits.set(ENPAR, self.parity.encode());

        bits.set(CLK_DIV, self.clock_divide.encode());

        bits.set(SINGLE, self.single.encode());

        bits.set(REJ60, self.reject60.encode());

        let filter_word = self.filter_word.encode();
        bits.set(FS9, filter_word[0]);
        bits.set(FS8, filter_word[1]);
        bits.set(FS7, filter_word[2]);
        bits.set(FS6, filter_word[3]);
        bits.set(FS5, filter_word[4]);
        bits.set(FS4, filter_word[5]);
        bits.set(FS3, filter_word[6]);
        bits.set(FS2, filter_word[7]);
        bits.set(FS1, filter_word[8]);
        bits.set(FS0, filter_word[9]);

        bytes
    }
}

/// Mode
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Mode {
    #[default]
    ContinuosConversion,
    SingleConversion,
    Idle,
    PowerDown,
    InternalZeroScaleCalibration,
    InternalFullScaleCalibration,
    SystemZeroScaleCalibration,
    SystemFullScaleCalibration,
}
impl Mode {
    pub fn decode(md2: bool, md1: bool, md0: bool) -> Self {
        match (md2, md1, md0) {
            (false, false, false) => Mode::ContinuosConversion,
            (false, false, true) => Mode::SingleConversion,
            (false, true, false) => Mode::Idle,
            (false, true, true) => Mode::PowerDown,
            (true, false, false) => Mode::InternalZeroScaleCalibration,
            (true, false, true) => Mode::InternalFullScaleCalibration,
            (true, true, false) => Mode::SystemZeroScaleCalibration,
            (true, true, true) => Mode::SystemFullScaleCalibration,
        }
    }
    pub fn encode(&self) -> [bool; 3] {
        match self {
            Mode::ContinuosConversion => [false, false, false],
            Mode::SingleConversion => [false, false, true],
            Mode::Idle => [false, true, false],
            Mode::PowerDown => [false, true, true],
            Mode::InternalZeroScaleCalibration => [true, false, false],
            Mode::InternalFullScaleCalibration => [true, false, true],
            Mode::SystemZeroScaleCalibration => [true, true, false],
            Mode::SystemFullScaleCalibration => [true, true, true],
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum TransmitStatus {
    #[default]
    Disabled,
    Enabled,
}
impl TransmitStatus {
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

/// Clock source
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ClockSource {
    ExternalCrystal,
    ExternalClock,
    #[default]
    InternalClock,
    InternalClock2,
}
impl ClockSource {
    pub fn decode(clk1: bool, clk0: bool) -> Self {
        match (clk1, clk0) {
            (false, false) => Self::ExternalCrystal,
            (false, true) => Self::ExternalClock,
            (true, false) => Self::InternalClock,
            (true, true) => Self::InternalClock2,
        }
    }

    pub fn encode(&self) -> [bool; 2] {
        match self {
            Self::ExternalCrystal => [false, false],
            Self::ExternalClock => [false, true],
            Self::InternalClock => [true, false],
            Self::InternalClock2 => [true, true],
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum FastSettlingFilter {
    #[default]
    NoAveraging,
    Average2,
    Average8,
    Average16,
}
impl FastSettlingFilter {
    pub fn decode(avg1: bool, avg0: bool) -> Self {
        match (avg1, avg0) {
            (false, false) => Self::NoAveraging,
            (false, true) => Self::Average2,
            (true, false) => Self::Average8,
            (true, true) => Self::Average16,
        }
    }

    pub fn encode(&self) -> [bool; 2] {
        match self {
            Self::NoAveraging => [false, false],
            Self::Average2 => [false, true],
            Self::Average8 => [true, false],
            Self::Average16 => [true, true],
        }
    }
}

/// Filter
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Filter {
    Sync3,
    #[default]
    Sync4,
}
impl Filter {
    pub fn decode(bit: bool) -> Self {
        match bit {
            false => Filter::Sync4,
            true => Filter::Sync3,
        }
    }

    pub fn encode(&self) -> bool {
        match self {
            Filter::Sync4 => false,
            Filter::Sync3 => true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Parity {
    #[default]
    Disabled,
    Enabled,
}
impl Parity {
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
pub enum ClockDivide {
    #[default]
    Disabled,
    Enabled,
}
impl ClockDivide {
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
pub enum Single {
    #[default]
    Disabled,
    Enabled,
}
impl Single {
    pub fn decode(bit: bool) -> Self {
        match bit {
            false => Single::Disabled,
            true => Single::Enabled,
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
pub enum Reject60 {
    #[default]
    Disabled,
    Enabled,
}
impl Reject60 {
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
pub struct FilterWord(pub u32);
impl FilterWord {
    pub fn decode(bits: &BitSlice<u8, Msb0>) -> Self {
        let bits = bits.load_be::<u32>();
        Self(bits)
    }

    pub fn encode(&self) -> BitVec<u8, Msb0> {
        let mut bits = bitvec![u8, Msb0; 0; 10];
        bits.store_be(self.0);
        bits
    }
}

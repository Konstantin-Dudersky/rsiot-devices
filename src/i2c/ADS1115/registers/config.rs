use std::time::Duration;

use bitvec::{field::BitField, order::Msb0, view::BitView};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub os: bool,
    pub mux: ConfigMux,
    pub pga: ConfigPga,
    pub mode: bool,
    pub dr: ConfigDr,
    pub comp_mode: bool,
    pub comp_pol: bool,
    pub comp_lat: bool,
    pub comp_que: ConfigCompQue,
}

impl Config {
    pub fn encode(&self) -> [u8; 2] {
        let mut config = [0u8; 2];
        let bits = config.view_bits_mut::<Msb0>();

        bits.set(0, self.os);
        bits[1..4].store_be(self.mux.encode());
        bits[4..7].store_be(self.pga.encode());
        bits.set(7, self.mode);
        bits[8..11].store_be(self.dr.encode());
        bits.set(11, self.comp_mode);
        bits.set(12, self.comp_pol);
        bits.set(13, self.comp_lat);
        bits[14..16].store_be(self.comp_que.encode());

        config
    }

    pub fn decode(byte_1: u8, byte_0: u8) -> Self {
        let data = [byte_1, byte_0];
        let bits = data.view_bits::<Msb0>();

        Self {
            os: bits[0],
            mux: ConfigMux::decode(bits[1], bits[2], bits[3]),
            pga: ConfigPga::decode(bits[4], bits[5], bits[6]),
            mode: bits[7],
            dr: ConfigDr::decode(bits[8], bits[9], bits[10]),
            comp_mode: bits[11],
            comp_pol: bits[12],
            comp_lat: bits[13],
            comp_que: ConfigCompQue::decode(bits[14], bits[15]),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ConfigMux {
    #[default]
    Ain0Ain1,
    Ain0Ain3,
    Ain1Ain3,
    Ain2Ain3,
    Ain0Gnd,
    Ain1Gnd,
    Ain2Gnd,
    Ain3Gnd,
}
impl ConfigMux {
    pub fn encode(&self) -> u8 {
        match self {
            ConfigMux::Ain0Ain1 => 0,
            ConfigMux::Ain0Ain3 => 1,
            ConfigMux::Ain1Ain3 => 2,
            ConfigMux::Ain2Ain3 => 3,
            ConfigMux::Ain0Gnd => 4,
            ConfigMux::Ain1Gnd => 5,
            ConfigMux::Ain2Gnd => 6,
            ConfigMux::Ain3Gnd => 7,
        }
    }
    pub fn decode(bit_2: bool, bit_1: bool, bit_0: bool) -> Self {
        match (bit_2, bit_1, bit_0) {
            (false, false, false) => Self::Ain0Ain1,
            (false, false, true) => Self::Ain0Ain3,
            (false, true, false) => Self::Ain1Ain3,
            (false, true, true) => Self::Ain2Ain3,
            (true, false, false) => Self::Ain0Gnd,
            (true, false, true) => Self::Ain1Gnd,
            (true, true, false) => Self::Ain2Gnd,
            (true, true, true) => Self::Ain3Gnd,
        }
    }
}

/// Настройка усилителя PGA
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ConfigPga {
    /// Предел измерения ±6.144 В
    _6p144,

    /// Предел измерения ±4.096 В
    _4p096,

    /// Предел измерения ±2.048 В
    #[default]
    _2p048,

    /// Предел измерения ±1.024 В
    _1p024,

    /// Предел измерения ±0.512 В
    _0p512,

    /// Предел измерения ±0.256 В
    _0p256,
}
impl ConfigPga {
    /// Кодирование
    pub fn encode(&self) -> u8 {
        match self {
            ConfigPga::_6p144 => 0,
            ConfigPga::_4p096 => 1,
            ConfigPga::_2p048 => 2,
            ConfigPga::_1p024 => 3,
            ConfigPga::_0p512 => 4,
            ConfigPga::_0p256 => 5,
        }
    }

    /// Декодирование
    pub fn decode(bit_2: bool, bit_1: bool, bit_0: bool) -> Self {
        match (bit_2, bit_1, bit_0) {
            (false, false, false) => Self::_6p144,
            (false, false, true) => Self::_4p096,
            (false, true, false) => Self::_2p048,
            (false, true, true) => Self::_1p024,
            (true, false, false) => Self::_0p512,
            (true, false, true) => Self::_0p256,
            (true, true, false) => Self::_0p256,
            (true, true, true) => Self::_0p256,
        }
    }

    /// Численное значение полного диапазона
    pub fn full_scale_range(&self) -> f64 {
        match self {
            ConfigPga::_6p144 => 6.144,
            ConfigPga::_4p096 => 4.096,
            ConfigPga::_2p048 => 2.048,
            ConfigPga::_1p024 => 1.024,
            ConfigPga::_0p512 => 0.512,
            ConfigPga::_0p256 => 0.256,
        }
    }
}

/// Скорость обновления
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ConfigDr {
    /// 8 SPS (samples per second)
    _8SPS,
    /// 16 SPS (samples per second)
    _16SPS,
    /// 32 SPS (samples per second)
    _32SPS,
    /// 64 SPS (samples per second)
    _64SPS,
    /// 128 SPS (samples per second)
    #[default]
    _128SPS,
    /// 250 SPS (samples per second)
    _250SPS,
    /// 475 SPS (samples per second)
    _475SPS,
    /// 860 SPS (samples per second)
    _860SPS,
}
impl ConfigDr {
    /// Кодирование
    pub fn encode(&self) -> u8 {
        match self {
            ConfigDr::_8SPS => 0,
            ConfigDr::_16SPS => 1,
            ConfigDr::_32SPS => 2,
            ConfigDr::_64SPS => 3,
            ConfigDr::_128SPS => 4,
            ConfigDr::_250SPS => 5,
            ConfigDr::_475SPS => 6,
            ConfigDr::_860SPS => 7,
        }
    }

    /// Декодирование
    pub fn decode(bit_2: bool, bit_1: bool, bit_0: bool) -> Self {
        match (bit_2, bit_1, bit_0) {
            (false, false, false) => ConfigDr::_8SPS,
            (false, false, true) => ConfigDr::_16SPS,
            (false, true, false) => ConfigDr::_32SPS,
            (false, true, true) => ConfigDr::_64SPS,
            (true, false, false) => ConfigDr::_128SPS,
            (true, false, true) => ConfigDr::_250SPS,
            (true, true, false) => ConfigDr::_475SPS,
            (true, true, true) => ConfigDr::_860SPS,
        }
    }
    /// Время ожидания запроса чтения после регистра
    pub fn wait_time(&self) -> Duration {
        match self {
            ConfigDr::_8SPS => Duration::from_millis(250),
            ConfigDr::_16SPS => Duration::from_millis(125),
            ConfigDr::_32SPS => Duration::from_millis(63),
            ConfigDr::_64SPS => Duration::from_millis(32),
            ConfigDr::_128SPS => Duration::from_millis(16),
            ConfigDr::_250SPS => Duration::from_millis(8),
            ConfigDr::_475SPS => Duration::from_millis(5),
            ConfigDr::_860SPS => Duration::from_millis(3),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum ConfigCompQue {
    AssertOneConversion,
    AssertTwoConversion,
    AssertFourConversion,
    #[default]
    Disable,
}
impl ConfigCompQue {
    pub fn encode(&self) -> u8 {
        match self {
            ConfigCompQue::AssertOneConversion => 0,
            ConfigCompQue::AssertTwoConversion => 1,
            ConfigCompQue::AssertFourConversion => 2,
            ConfigCompQue::Disable => 3,
        }
    }
    pub fn decode(bit_1: bool, bit_0: bool) -> Self {
        match (bit_1, bit_0) {
            (false, false) => ConfigCompQue::AssertOneConversion,
            (false, true) => ConfigCompQue::AssertTwoConversion,
            (true, false) => ConfigCompQue::AssertFourConversion,
            (true, true) => ConfigCompQue::Disable,
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_config_encode() {
        let config = Config {
            os: true,
            mux: ConfigMux::Ain2Ain3,
            pga: ConfigPga::_0p256,
            mode: true,
            dr: ConfigDr::_64SPS,
            comp_mode: false,
            comp_pol: false,
            comp_lat: false,
            comp_que: ConfigCompQue::Disable,
        };

        assert_eq!(config.encode(), [0b1011_1011, 0b0110_0011]);

        let config_new = Config::decode(0b1011_1011, 0b0110_0011);
        assert_eq!(config_new, config);
    }
}

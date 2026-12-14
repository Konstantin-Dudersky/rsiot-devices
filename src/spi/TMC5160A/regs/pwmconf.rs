use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x70 - Voltage PWM mode chopper configuration
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct PWMCONF {
    /// PWM automatic scale amplitude limit when switching on
    pub PWM_LIM: u8,

    /// Regulation loop gradient
    pub PWM_REG: u8,

    /// Allows different freewheel standstill modes
    pub freewheel: u8,

    /// PWM automatic gradient adaptation
    pub pwm_autograd: bool,

    /// PWM automatic amplitude scaling
    pub pwm_autoscale: bool,

    /// PWM frequency selection
    pub pwm_freq: u8,

    /// User defined amplitude gradient
    pub PWM_GRAD: u8,

    /// User defined amplitude (offset)
    pub PWM_OFS: u8,
}

impl PWMCONF {
    /// Addess
    pub const ADDRESS: u8 = 0x70;

    /// Команды SPI для чтения значения
    pub fn ops_read() -> [Operation; 2] {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS);

        req.swap(0, 4);
        req.swap(1, 3);

        [Operation::Write(req), Operation::Read { read_size: 5 }]
    }

    /// Команды SPI для записи значения
    pub fn op_write(&self) -> Operation {
        let mut req = vec![0_u8; 5];
        let bits = req.view_bits_mut::<Lsb0>();

        bits[32..=39].store_le(Self::ADDRESS + WRITE_OFFSET);

        let self_u32: u32 = self.into();
        bits[0..=31].store_le(self_u32);

        req.swap(0, 4);
        req.swap(1, 3);

        Operation::Write(req)
    }
}

impl Default for PWMCONF {
    fn default() -> Self {
        Self {
            PWM_LIM: 12,
            PWM_REG: 4,
            freewheel: 0,
            pwm_autograd: true,
            pwm_autoscale: true,
            pwm_freq: 0,
            PWM_GRAD: 0,
            PWM_OFS: 30,
        }
    }
}

impl From<&PWMCONF> for u32 {
    fn from(value: &PWMCONF) -> Self {
        let mut v: u32 = 0;
        let bits = v.view_bits_mut::<Lsb0>();

        bits[28..=31].store_le(value.PWM_LIM);
        bits[24..=27].store_le(value.PWM_REG);
        bits[20..=21].store_le(value.freewheel);
        bits.set(19, value.pwm_autograd);
        bits.set(18, value.pwm_autoscale);
        bits[16..=17].store_le(value.pwm_freq);
        bits[8..=15].store_le(value.PWM_GRAD);
        bits[0..=7].store_le(value.PWM_OFS);

        v
    }
}

impl From<PWMCONF> for u32 {
    fn from(value: PWMCONF) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for PWMCONF {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            PWM_LIM: bits[28..=31].load_le(),
            PWM_REG: bits[24..=27].load_le(),
            freewheel: bits[20..=21].load_le(),
            pwm_autograd: bits[19],
            pwm_autoscale: bits[18],
            pwm_freq: bits[16..=17].load_le(),
            PWM_GRAD: bits[8..=15].load_le(),
            PWM_OFS: bits[0..=7].load_le(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_default() {
        let left = PWMCONF::default().op_write();
        let right = Operation::Write(vec![0xF0, 0xC4, 0x0C, 0x00, 0x1E]);
        assert_eq!(left, right)
    }
}

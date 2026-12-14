use bitvec::{field::BitField, order::Lsb0, view::BitView};
use rsiot::components_config::spi_master::Operation;
use serde::{Deserialize, Serialize};

use super::WRITE_OFFSET;

/// 0x00 - Global configuration flags
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct GCONF {
    /// Zero crossing recalibration during driver disable
    pub recalibrate: bool,

    /// Timeout for step execution until standstill detection
    pub faststandstill: bool,

    /// StealthChop voltage PWM mode enabled
    pub en_pwm_mode: bool,

    /// Enable step input filtering for StealthChop optimization with external step source
    pub multistep_filt: bool,

    /// Inverse motor direction
    pub shaft: bool,

    /// Enable DIAG0 active on driver errors
    pub diag0_error: bool,

    ///  Enable DIAG0 active on driver over temperature prewarning
    pub diag0_otpw: bool,

    /// Enable DIAG0 active on motor stall
    pub diag0_stall: bool,

    /// Enable DIAG1 active on motor stall
    pub diag1_stall: bool,

    /// Enable DIAG1 active on index position
    pub diag1_index: bool,

    /// Enable DIAG1 active when chopper is on
    pub diag1_onstate: bool,

    /// Enable output toggle when steps are skipped in DcStep mode
    pub diag1_steps_skipped: bool,

    /// Enable SWN_DIAG0 push pull output
    pub diag0_int_pushpull: bool,

    /// Enable SWP_DIAG1 push pull output
    pub diag1_poscomp_pushpull: bool,

    /// - false: Hysteresis for step frequency comparison is 1/16
    /// - true: Hysteresis for step frequency comparison is 1/32
    pub small_hysteresis: bool,

    /// - false: Normal operation
    /// - true: Emergency stop
    pub stop_enable: bool,

    /// - false: Normal operation
    /// - Motor coil currents and polarity directly programmed via serial interface
    pub direct_mode: bool,

    /// - false: Normal operation
    /// - true: Enable analog test output on pin ENCN_DCO
    pub test_mode: bool,
}

impl GCONF {
    /// Addess
    pub const ADDRESS: u8 = 0x00;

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

impl Default for GCONF {
    fn default() -> Self {
        Self {
            recalibrate: true,
            faststandstill: false,
            en_pwm_mode: false,
            multistep_filt: true,
            shaft: false,
            diag0_error: false,
            diag0_otpw: false,
            diag0_stall: false,
            diag1_stall: false,
            diag1_index: false,
            diag1_onstate: false,
            diag1_steps_skipped: false,
            diag0_int_pushpull: false,
            diag1_poscomp_pushpull: false,
            small_hysteresis: false,
            stop_enable: false,
            direct_mode: false,
            test_mode: false,
        }
    }
}

impl From<&GCONF> for u32 {
    fn from(value: &GCONF) -> Self {
        let mut v: u32 = 0;
        let bits = v.view_bits_mut::<Lsb0>();

        bits.set(0, value.recalibrate);
        bits.set(1, value.faststandstill);
        bits.set(2, value.en_pwm_mode);
        bits.set(3, value.multistep_filt);
        bits.set(4, value.shaft);
        bits.set(5, value.diag0_error);
        bits.set(6, value.diag0_otpw);
        bits.set(7, value.diag0_stall);
        bits.set(8, value.diag1_stall);
        bits.set(9, value.diag1_index);
        bits.set(10, value.diag1_onstate);
        bits.set(11, value.diag1_steps_skipped);
        bits.set(12, value.diag0_int_pushpull);
        bits.set(13, value.diag1_poscomp_pushpull);
        bits.set(14, value.small_hysteresis);
        bits.set(15, value.stop_enable);
        bits.set(16, value.direct_mode);
        bits.set(17, value.test_mode);

        v
    }
}

impl From<GCONF> for u32 {
    fn from(value: GCONF) -> Self {
        Self::from(&value)
    }
}

impl From<u32> for GCONF {
    fn from(value: u32) -> Self {
        let bits = value.view_bits::<Lsb0>();
        Self {
            recalibrate: bits[0],
            faststandstill: bits[1],
            en_pwm_mode: bits[2],
            multistep_filt: bits[3],
            shaft: bits[4],
            diag0_error: bits[5],
            diag0_otpw: bits[6],
            diag0_stall: bits[7],
            diag1_stall: bits[8],
            diag1_index: bits[9],
            diag1_onstate: bits[10],
            diag1_steps_skipped: bits[11],
            diag0_int_pushpull: bits[12],
            diag1_poscomp_pushpull: bits[13],
            small_hysteresis: bits[14],
            stop_enable: bits[15],
            direct_mode: bits[16],
            test_mode: bits[17],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_default() {
        let left = GCONF::default().op_write();
        let right = Operation::Write(vec![0x80, 0x00, 0x00, 0x00, 0x09]);
        assert_eq!(left, right)
    }
}

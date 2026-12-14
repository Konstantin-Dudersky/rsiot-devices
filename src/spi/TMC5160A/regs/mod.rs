//! Регистры

#![allow(non_camel_case_types)]

mod a1;
mod amax;
mod chopconf;
mod d1;
mod dmax;
mod drv_conf;
mod drv_status;
mod gconf;
mod globalscaler;
mod gstat;
mod ihold_irun;
mod ioin;
mod lost_steps;
mod offset_read;
mod pwm_auto;
mod pwm_scale;
mod pwmconf;
mod ramp_stat;
mod rampmode;
mod spi_status;
mod sw_mode;
mod tcoolthrs;
mod thigh;
mod tpowerdown;
mod tpwmthrs;
mod tstep;
mod tzerowait;
mod v1;
mod vactual;
mod vdcmin;
mod vmax;
mod vstart;
mod vstop;
mod xactual;
mod xlatch;
mod xtarget;

pub use {
    a1::A1, amax::AMAX, chopconf::CHOPCONF, d1::D1, dmax::DMAX, drv_conf::DRV_CONF,
    drv_status::DRV_STATUS, gconf::GCONF, globalscaler::GLOBALSCALER, gstat::GSTAT,
    ihold_irun::IHOLD_IRUN, ioin::IOIN, lost_steps::LOST_STEPS, offset_read::OFFSET_READ,
    pwm_auto::PWM_AUTO, pwm_scale::PWM_SCALE, pwmconf::PWMCONF, ramp_stat::RAMP_STAT,
    rampmode::RAMPMODE, spi_status::SPI_STATUS, sw_mode::SW_MODE, tcoolthrs::TCOOLTHRS,
    thigh::THIGH, tpowerdown::TPOWERDOWN, tpwmthrs::TPWMTHRS, tstep::TSTEP, tzerowait::TZEROWAIT,
    v1::V1, vactual::VACTUAL, vdcmin::VDCMIN, vmax::VMAX, vstart::VSTART, vstop::VSTOP,
    xactual::XACTUAL, xlatch::XLATCH, xtarget::XTARGET,
};

const WRITE_OFFSET: u8 = 0x80;

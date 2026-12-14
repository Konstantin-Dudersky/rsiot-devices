#![allow(non_camel_case_types)]

mod algo_ctrl1;
mod algo_debug1;
mod algo_debug2;
mod algo_status;
mod algo_status_mpet;
mod algorithm_state;
mod bus_current;
mod closed_loop1;
mod closed_loop2;
mod closed_loop3;
mod closed_loop4;
mod control_word;
mod controller_fault_status;
mod csa_gain_feedback;
mod device_config1;
mod device_config2;
mod fault_config1;
mod fault_config2;
mod fg_speed_fdbk;
mod gate_driver_fault_status;
mod gd_config1;
mod gd_config2;
mod int_algo_1;
mod int_algo_2;
mod isd_config;
mod motor_startup1;
mod motor_startup2;
mod mtr_params;
mod peri_config1;
mod phase_current_a;
mod pin_config;
mod ref_profiles1;
mod ref_profiles2;
mod ref_profiles3;
mod ref_profiles4;
mod ref_profiles5;
mod ref_profiles6;
mod rev_drive_config;
mod vm_voltage;

pub use {
    algo_ctrl1::ALGO_CTRL1, algo_debug1::ALGO_DEBUG1, algo_debug2::ALGO_DEBUG2,
    algo_status::ALGO_STATUS, algo_status_mpet::ALGO_STATUS_MPET, algorithm_state::ALGORITHM_STATE,
    bus_current::BUS_CURRENT, closed_loop1::CLOSED_LOOP1, closed_loop2::CLOSED_LOOP2,
    closed_loop3::CLOSED_LOOP3, closed_loop4::CLOSED_LOOP4, control_word::ControlWord,
    controller_fault_status::CONTROLLER_FAULT_STATUS, csa_gain_feedback::CSA_GAIN_FEEDBACK,
    device_config1::DEVICE_CONFIG1, device_config2::DEVICE_CONFIG2, fault_config1::FAULT_CONFIG1,
    fault_config2::FAULT_CONFIG2, fg_speed_fdbk::FG_SPEED_FDBK,
    gate_driver_fault_status::GATE_DRIVER_FAULT_STATUS, gd_config1::GD_CONFIG1,
    gd_config2::GD_CONFIG2, int_algo_1::INT_ALGO_1, int_algo_2::INT_ALGO_2, isd_config::ISD_CONFIG,
    motor_startup1::MOTOR_STARTUP1, motor_startup2::MOTOR_STARTUP2, mtr_params::MTR_PARAMS,
    peri_config1::PERI_CONFIG1, phase_current_a::PHASE_CURRENT_A, pin_config::PIN_CONFIG,
    ref_profiles1::REF_PROFILES1, ref_profiles2::REF_PROFILES2, ref_profiles3::REF_PROFILES3,
    ref_profiles4::REF_PROFILES4, ref_profiles5::REF_PROFILES5, ref_profiles6::REF_PROFILES6,
    rev_drive_config::REV_DRIVE_CONFIG, vm_voltage::VM_VOLTAGE,
};

use super::Error;

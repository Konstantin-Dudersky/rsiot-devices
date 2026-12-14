//! Опрос АЦП ADS1115

mod buffer;
mod device;
mod output_data;
mod registers;
mod request_kind;

pub use {
    buffer::Buffer,
    device::Device,
    output_data::OutputData,
    registers::config::{ConfigDr, ConfigPga},
};

const DEVICE_NAME: &str = "ADS1115";

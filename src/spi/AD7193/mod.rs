//! АЦП AD7193

#![allow(non_snake_case)]

mod buffer;
mod device;
mod output_data;
mod regs;
mod request_kind;

pub use {
    buffer::Buffer, device::Device, output_data::OutputData, regs::configuration::ChannelSelect,
};

const DEVICE_NAME: &str = "AD7193";

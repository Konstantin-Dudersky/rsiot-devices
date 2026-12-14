//! GPIO-расширитель MCP23017

mod buffer;
mod device;
mod ops;
mod output_data;
mod regs;
mod request_kind;

pub use {
    buffer::{Buffer, ConfigPin, WriteOutput},
    device::Device,
    output_data::OutputData,
};

const DEVICE_NAME: &str = "MCP23017";

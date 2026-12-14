//! TMC5160A

#![allow(non_snake_case)]

mod buffer;
mod device;
mod output_data;
pub mod regs;
mod request_kind;

pub use {
    buffer::{Buffer, DefaultData},
    device::Device,
    output_data::OutputData,
};

const DEVICE_NAME: &str = "TMC5160A";

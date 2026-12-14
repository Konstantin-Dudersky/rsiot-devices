//! Коммуникация с драйвером двигателей BLDC MCF8329A

mod buffer;
mod device;
mod error;
mod output_data;
pub mod regs;
mod request_kind;

pub use {buffer::Buffer, device::Device, error::Error, output_data::OutputData};

const DEVICE_NAME: &str = "MCF8329A";

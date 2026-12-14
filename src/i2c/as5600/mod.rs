//! Магнитный датчик уголового положения AS5600

mod buffer;
mod device;
mod output_data;
mod request_kind;

pub use {buffer::Buffer, device::Device, output_data::OutputData};

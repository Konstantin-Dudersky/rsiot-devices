//! Драйвера устройств для работы по шине SPI

pub mod AD7193;
pub mod TMC5160A;
pub mod ads8688;
pub mod xpt2046;

use async_trait::async_trait;
use rsiot::{
    components_config::{
        master_device::{BufferBound, ConfigPeriodicRequest, DeviceBase, DeviceTrait},
        spi_master::{FieldbusRequest, FieldbusResponse, Operation},
    },
    message::{Message, MsgDataBound},
};
use std::time::Duration;
use tokio::sync::mpsc;

fn device_id(name: impl AsRef<str>) -> String {
    name.as_ref().to_string()
}

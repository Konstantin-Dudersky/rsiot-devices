use std::time::Duration;

use async_trait::async_trait;
use rsiot::{
    components_config::{
        i2c_master::{FieldbusRequest, FieldbusResponse, I2cAddress, Operation},
        master_device::{
            ConfigPeriodicRequest, DeviceBase, DeviceTrait, FieldbusDiagMsg, ResponseResult, Result,
        },
    },
    executor::MsgBusInput,
    message::{Message, MsgDataBound},
};
use tokio::sync::mpsc;
use tracing::{trace, warn};

use super::{
    buffer::{Config, WriteData},
    regs,
    request_kind::RequestKind,
    Buffer, ConfigPin, DEVICE_NAME,
};

/// GPIO-расширитель MCP23017
#[derive(Clone, Debug)]
pub struct Device<TMsg>
where
    TMsg: MsgDataBound,
{
    /// Адрес:
    pub address: I2cAddress,

    pub pin_gpa0: ConfigPin,
    pub pin_gpa1: ConfigPin,
    pub pin_gpa2: ConfigPin,
    pub pin_gpa3: ConfigPin,
    pub pin_gpa4: ConfigPin,
    pub pin_gpa5: ConfigPin,
    pub pin_gpa6: ConfigPin,
    pub pin_gpa7: ConfigPin,
    pub pin_gpb0: ConfigPin,
    pub pin_gpb1: ConfigPin,
    pub pin_gpb2: ConfigPin,
    pub pin_gpb3: ConfigPin,
    pub pin_gpb4: ConfigPin,
    pub pin_gpb5: ConfigPin,
    pub pin_gpb6: ConfigPin,
    pub pin_gpb7: ConfigPin,

    /// Период чтения данных
    pub request_period: Duration,

    /// Преобразование данных из буфера в исходящие сообщения
    pub fn_input: fn(&TMsg, &mut Buffer) -> (),

    /// Преобразование данных из буфера в исходящие сообщения
    pub fn_output: fn(&mut Buffer) -> Vec<TMsg>,
}

#[async_trait]
impl<TMsg> DeviceTrait<TMsg, FieldbusRequest, FieldbusResponse> for Device<TMsg>
where
    TMsg: MsgDataBound + 'static,
{
    async fn spawn(
        self: Box<Self>,
        ch_rx_msgbus_to_device: MsgBusInput<TMsg>,
        ch_tx_device_to_fieldbus: mpsc::Sender<FieldbusRequest>,
        ch_rx_fieldbus_to_device: mpsc::Receiver<FieldbusResponse>,
        ch_tx_device_to_msgbus: mpsc::Sender<Message<TMsg>>,
        ch_tx_device_to_diag: mpsc::Sender<FieldbusDiagMsg>,
    ) -> Result<()> {
        let periodic_requests = vec![ConfigPeriodicRequest {
            period: self.request_period,
            fn_requests: |buffer: &Buffer| {
                let mut requests = vec![];

                let req = FieldbusRequest::new(
                    buffer.config.address,
                    RequestKind::ReadValues,
                    vec![Operation::WriteRead {
                        write_data: vec![0x3B],
                        read_size: 14,
                    }],
                );
                requests.push(req);

                Ok(requests)
            },
        }];

        let buffer_default = Buffer {
            config: Config {
                address: self.address,
                pin_gpa0: self.pin_gpa0,
                pin_gpa1: self.pin_gpa1,
                pin_gpa2: self.pin_gpa2,
                pin_gpa3: self.pin_gpa3,
                pin_gpa4: self.pin_gpa4,
                pin_gpa5: self.pin_gpa5,
                pin_gpa6: self.pin_gpa6,
                pin_gpa7: self.pin_gpa7,
                pin_gpb0: self.pin_gpb0,
                pin_gpb1: self.pin_gpb1,
                pin_gpb2: self.pin_gpb2,
                pin_gpb3: self.pin_gpb3,
                pin_gpb4: self.pin_gpb4,
                pin_gpb5: self.pin_gpb5,
                pin_gpb6: self.pin_gpb6,
                pin_gpb7: self.pin_gpb7,
            },
            write_data: WriteData::default(),
            ..Default::default()
        };

        let device = DeviceBase {
            fn_init_requests,
            periodic_requests,
            fn_msgs_to_buffer: self.fn_input,
            buffer_to_request_period: Duration::from_millis(1000),
            fn_buffer_to_request,
            fn_response_to_buffer,
            fn_buffer_to_msgs: self.fn_output,
            buffer_default,
        };
        device
            .spawn(
                super::super::device_id(super::DEVICE_NAME, self.address),
                ch_rx_msgbus_to_device,
                ch_tx_device_to_fieldbus,
                ch_rx_fieldbus_to_device,
                ch_tx_device_to_msgbus,
                ch_tx_device_to_diag,
            )
            .await?;
        Ok(())
    }
}

fn fn_init_requests(buffer: &Buffer) -> Vec<FieldbusRequest> {
    let mut requests = vec![];

    let req = FieldbusRequest::new(
        buffer.config.address,
        RequestKind::Init,
        vec![
            regs::IODIR {
                side_a: true,
                gp0: matches!(buffer.config.pin_gpa0, ConfigPin::Input { .. }),
                gp1: matches!(buffer.config.pin_gpa1, ConfigPin::Input { .. }),
                gp2: matches!(buffer.config.pin_gpa2, ConfigPin::Input { .. }),
                gp3: matches!(buffer.config.pin_gpa3, ConfigPin::Input { .. }),
                gp4: matches!(buffer.config.pin_gpa4, ConfigPin::Input { .. }),
                gp5: matches!(buffer.config.pin_gpa5, ConfigPin::Input { .. }),
                gp6: matches!(buffer.config.pin_gpa6, ConfigPin::Input { .. }),
                gp7: matches!(buffer.config.pin_gpa7, ConfigPin::Input { .. }),
            }
            .op_write(),
            regs::IODIR {
                side_a: false,
                gp0: matches!(buffer.config.pin_gpb0, ConfigPin::Input { .. }),
                gp1: matches!(buffer.config.pin_gpb1, ConfigPin::Input { .. }),
                gp2: matches!(buffer.config.pin_gpb2, ConfigPin::Input { .. }),
                gp3: matches!(buffer.config.pin_gpb3, ConfigPin::Input { .. }),
                gp4: matches!(buffer.config.pin_gpb4, ConfigPin::Input { .. }),
                gp5: matches!(buffer.config.pin_gpb5, ConfigPin::Input { .. }),
                gp6: matches!(buffer.config.pin_gpb6, ConfigPin::Input { .. }),
                gp7: matches!(buffer.config.pin_gpb7, ConfigPin::Input { .. }),
            }
            .op_write(),
            regs::GPIO {
                side_a: true,
                gp0: false,
                gp1: false,
                gp2: false,
                gp3: false,
                gp4: false,
                gp5: false,
                gp6: false,
                gp7: false,
            }
            .op_write(),
        ],
    );
    requests.push(req);

    requests
}

fn fn_buffer_to_request(buffer: &mut Buffer) -> anyhow::Result<Vec<FieldbusRequest>> {
    let mut requests = vec![];

    if let Some(v) = buffer.write_data.set_outputs_a.take() {
        let req = FieldbusRequest::new(
            buffer.config.address,
            RequestKind::SetOutputA,
            vec![regs::GPIO {
                side_a: true,
                gp0: v.gp0,
                gp1: v.gp1,
                gp2: v.gp2,
                gp3: v.gp3,
                gp4: v.gp4,
                gp5: v.gp5,
                gp6: v.gp6,
                gp7: v.gp7,
            }
            .op_write()],
        );
        requests.push(req);
    }

    Ok(requests)
}

fn fn_response_to_buffer(
    response: FieldbusResponse,
    _buffer: &mut Buffer,
) -> anyhow::Result<ResponseResult> {
    trace!("Response: {:?}", response);

    let request_kind: RequestKind = response.request_kind.try_into()?;

    let _payload = match response.payload {
        Ok(payload) => payload,
        Err(err) => {
            warn!("Error reading {}: {}", DEVICE_NAME, err);
            return ResponseResult::error(err);
        }
    };

    match request_kind {
        RequestKind::Init => ResponseResult::ok_init_completed(),

        RequestKind::ReadValues => ResponseResult::ok(),

        RequestKind::SetOutputA => ResponseResult::ok(),
    }
}

//! Опрос тач-контроллера с помощью чипа XPT2046

use rsiot::{
    components_config::master_device::{Error, FieldbusDiagMsg, ResponseResult},
    executor::MsgBusInput,
};
use strum::FromRepr;
use tracing::{trace, warn};

use super::{
    async_trait, mpsc, BufferBound, ConfigPeriodicRequest, DeviceBase, DeviceTrait, Duration,
    FieldbusRequest, FieldbusResponse, Message, MsgDataBound, Operation,
};

/// Тестовое устройство
#[derive(Clone, Debug)]
pub struct Device<TMsg> {
    /// Период опроса
    pub request_period: Duration,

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
    ) -> Result<(), Error> {
        let device = DeviceBase {
            fn_init_requests: |_| vec![],
            periodic_requests: vec![ConfigPeriodicRequest {
                period: self.request_period,
                fn_requests: |_buffer| {
                    Ok(vec![FieldbusRequest::new(
                        RequestKind::XYPosition,
                        vec![
                            Operation::WriteRead(vec![0b1101_1000], 1),
                            Operation::WriteRead(vec![0b1001_1000], 1),
                        ],
                    )])
                },
            }],
            fn_msgs_to_buffer: |_msg, _buffer| (),
            buffer_to_request_period: Duration::from_millis(100),
            fn_buffer_to_request: |_buffer: &mut Buffer| Ok(vec![]),
            fn_response_to_buffer: |response: FieldbusResponse, buffer: &mut Buffer| {
                trace!("Response: {:?}", response);

                let payload = match response.payload {
                    Ok(payload) => payload,
                    Err(err) => {
                        warn!("Error reading AD7193: {}", err);
                        return ResponseResult::error(err);
                    }
                };

                let request_kind: RequestKind = response.request_kind.try_into()?;

                match request_kind {
                    RequestKind::XYPosition => {
                        let response_x = payload[0][0];
                        let response_y = payload[1][0];

                        if response_x == 0 {
                            buffer.x = 0;
                            buffer.y = 0;
                        } else {
                            buffer.x = response_x as u32;
                            buffer.y = response_y as u32;
                        }
                    }
                }

                ResponseResult::ok()
            },
            fn_buffer_to_msgs: self.fn_output,
            buffer_default: Buffer::default(),
        };
        device
            .spawn(
                "XPT2046",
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

/// Виды запросов
#[derive(FromRepr)]
enum RequestKind {
    XYPosition,
}
impl From<RequestKind> for u8 {
    fn from(value: RequestKind) -> Self {
        value as u8
    }
}

impl TryFrom<u8> for RequestKind {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        RequestKind::from_repr(value as usize).ok_or(Error::RequestKindUnknown(value))
    }
}

/// Буфер данных
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Buffer {
    /// Координата X
    pub x: u32,

    /// Координата Y
    pub y: u32,
}

impl BufferBound for Buffer {}

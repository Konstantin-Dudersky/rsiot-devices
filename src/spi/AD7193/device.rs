use std::time::Duration;

use async_trait::async_trait;
use rsiot::{
    components_config::{
        master_device::{
            ConfigPeriodicRequest, DeviceBase, DeviceTrait, FieldbusDiagMsg, ResponseResult, Result,
        },
        spi_master::{FieldbusRequest, FieldbusResponse, Operation},
    },
    executor::MsgBusInput,
    message::{Message, MsgDataBound},
};
use tokio::sync::mpsc;
use tracing::{info, trace, warn};

use super::{
    buffer::{self, Config, WriteData},
    regs,
    {request_kind::RequestKind, Buffer},
};

/// Датчик температуры и влажности AHT10
#[derive(Clone, Debug)]
pub struct Device<TMsg>
where
    TMsg: MsgDataBound,
{
    /// Выбранные каналы для чтения
    pub channels: regs::configuration::ChannelSelect,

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
            fn_requests: periodic_request,
        }];

        let buffer_default = Buffer {
            config: Config::default(),
            write_data: WriteData::default(),
            cyclic_request: buffer::CyclicRequest {
                is_wait_conv_result: false,
                channels: vec![
                    buffer::CyclicRequestChannels::Ain1Ain2,
                    buffer::CyclicRequestChannels::Ain3Ain4,
                    buffer::CyclicRequestChannels::Ain5Ain6,
                    buffer::CyclicRequestChannels::Ain7Ain8,
                    buffer::CyclicRequestChannels::Temperature,
                ],
                current_index: 0,
            },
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
                super::super::device_id(super::DEVICE_NAME),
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

fn fn_init_requests(_buffer: &Buffer) -> Vec<FieldbusRequest> {
    let mut operations: Vec<Operation> = vec![];
    // Сброс устройства
    operations.extend(regs::ops::Ops::reset());
    // Статус
    operations.push(regs::ops::Ops::read_status());
    // Режим
    operations.push(regs::ops::Ops::read_mode());
    // Конфигурация
    operations.push(regs::ops::Ops::read_configuration());
    // Данные
    operations.push(regs::ops::Ops::read_data());
    // Идентификатор
    operations.push(regs::ops::Ops::read_id());
    // GPOCON
    operations.push(regs::ops::Ops::read_gpocon());
    // Offset
    operations.push(regs::ops::Ops::read_offset());
    // FullScale
    operations.push(regs::ops::Ops::read_fullscale());

    // Читаем регистры при запуске
    let req_init = FieldbusRequest::new(RequestKind::Init, operations);

    vec![req_init]
}

// Основной запрос, который отправляется периодически
fn periodic_request(buffer: &Buffer) -> anyhow::Result<Vec<FieldbusRequest>> {
    let req = match buffer.cyclic_request.is_wait_conv_result {
        true => {
            // Запрашиваем сконвертированные данные

            FieldbusRequest::new(
                RequestKind::ReadConversionResult,
                vec![
                    regs::ops::Ops::read_data_with_status(),
                    regs::ops::Ops::read_configuration(),
                ],
            )
        }
        false => {
            // Устанавливаем параметры опроса следующего канала

            let current_index = buffer.cyclic_request.current_index;
            let channel = buffer.cyclic_request.channels[current_index];

            let operations: Vec<Operation> = vec![
                regs::ops::Ops::write_mode(regs::mode::Reg {
                    mode: regs::mode::Mode::SingleConversion,
                    transmit_status: regs::mode::TransmitStatus::Enabled,
                    clock_source: regs::mode::ClockSource::InternalClock,
                    fast_settling_filter: regs::mode::FastSettlingFilter::NoAveraging,
                    filter: regs::mode::Filter::Sync4,
                    parity: regs::mode::Parity::Disabled,
                    clock_divide: regs::mode::ClockDivide::Disabled,
                    single: regs::mode::Single::Disabled,
                    reject60: regs::mode::Reject60::Disabled,
                    filter_word: regs::mode::FilterWord(10),
                }),
                regs::ops::Ops::write_configuration(regs::configuration::Reg {
                    chop: regs::configuration::Chop::Enabled,
                    refsel: regs::configuration::RefSel::RefIn1,
                    pseudo: regs::configuration::Pseudo::Disabled,
                    channel_selected: regs::configuration::ChannelSelect {
                        ch0: matches!(channel, buffer::CyclicRequestChannels::Ain1Ain2),
                        ch1: matches!(channel, buffer::CyclicRequestChannels::Ain3Ain4),
                        ch2: matches!(channel, buffer::CyclicRequestChannels::Ain5Ain6),
                        ch3: matches!(channel, buffer::CyclicRequestChannels::Ain7Ain8),
                        ch4: false,
                        ch5: false,
                        ch6: false,
                        ch7: false,
                        temp: matches!(channel, buffer::CyclicRequestChannels::Temperature),
                        short: false,
                    },
                    burn: regs::configuration::Burn::Disabled,
                    ref_det: regs::configuration::RefDet::Enabled,
                    buffer: regs::configuration::Buffer::Enabled,
                    polarity: regs::configuration::Polarity::Bipolar,
                    gain: regs::configuration::Gain::_128,
                }),
                regs::ops::Ops::write_gpocon(regs::gpocon::Reg {
                    bpdsw: regs::gpocon::Bpdsw::On,
                    gp10en: regs::gpocon::GPB10en::Disabled,
                    gp32en: regs::gpocon::GPB32en::Disabled,
                    p0_state: regs::gpocon::PinOutputState::Off,
                    p1_state: regs::gpocon::PinOutputState::Off,
                    p2_state: regs::gpocon::PinOutputState::Off,
                    p3_state: regs::gpocon::PinOutputState::Off,
                }),
            ];
            FieldbusRequest::new(RequestKind::WriteConversionConfig, operations)
        }
    };

    Ok(vec![req])
}

fn fn_buffer_to_request(_buffer: &mut Buffer) -> anyhow::Result<Vec<FieldbusRequest>> {
    Ok(vec![])
}

fn fn_response_to_buffer(
    response: FieldbusResponse,
    buffer: &mut Buffer,
) -> anyhow::Result<ResponseResult> {
    trace!("Response: {:?}", response);

    let request_kind: RequestKind = response.request_kind.try_into()?;

    let payload = match response.payload {
        Ok(payload) => payload,
        Err(err) => {
            warn!("Error reading AD7193: {}", err);
            return ResponseResult::error(err);
        }
    };

    match request_kind {
        RequestKind::Init => {
            info!("AD7193 init request result: ");
            info!("Status: {:x?}", payload[2]);
            info!("Mode: {:x?}", payload[3]);
            info!("Configuration: {:x?}", payload[4]);
            info!("Data: {:x?}", payload[5]);
            info!("ID: {:x?}", payload[6]);
            info!("GPOCON: {:x?}", payload[7]);
            info!("Offset: {:x?}", payload[8]);
            info!("FullScale: {:x?}", payload[9]);

            ResponseResult::ok_init_completed()
        }

        RequestKind::WriteConversionConfig => {
            buffer.cyclic_request.is_wait_conv_result = true;
            ResponseResult::ok()
        }

        RequestKind::ReadConversionResult => {
            let ds = regs::data_with_status::Reg::decode(&payload[0]);

            if !matches!(ds.status.ready, regs::status::Ready::Ready) {
                return ResponseResult::ok();
            }

            match ds.status.channel {
                regs::status::Channel::Ain1Ain2 => {
                    let volt = code_to_voltage(
                        ds.data,
                        regs::configuration::Gain::_128,
                        regs::configuration::Polarity::Bipolar,
                    );
                    buffer.read_data.Ain1Ain2 = Some(volt);
                }
                regs::status::Channel::Ain3Ain4 => {
                    let volt = code_to_voltage(
                        ds.data,
                        regs::configuration::Gain::_128,
                        regs::configuration::Polarity::Bipolar,
                    );
                    buffer.read_data.Ain3Ain4 = Some(volt);
                }
                regs::status::Channel::Ain5Ain6 => {
                    let volt = code_to_voltage(
                        ds.data,
                        regs::configuration::Gain::_128,
                        regs::configuration::Polarity::Bipolar,
                    );
                    buffer.read_data.Ain5Ain6 = Some(volt);
                }
                regs::status::Channel::Ain7Ain8 => {
                    let volt = code_to_voltage(
                        ds.data,
                        regs::configuration::Gain::_128,
                        regs::configuration::Polarity::Bipolar,
                    );
                    buffer.read_data.Ain7Ain8 = Some(volt);
                }
                regs::status::Channel::Ain1Aincom => todo!(),
                regs::status::Channel::Ain2Aincom => todo!(),
                regs::status::Channel::Ain3Aincom => todo!(),
                regs::status::Channel::Ain4Aincom => todo!(),
                regs::status::Channel::Ain5Aincom => todo!(),
                regs::status::Channel::Ain6Aincom => todo!(),
                regs::status::Channel::Ain7Aincom => todo!(),
                regs::status::Channel::Ain8Aincom => todo!(),
                regs::status::Channel::Temperature => {
                    let temp = code_to_temp(ds.data);
                    buffer.read_data.Temperature = Some(temp);
                }
                regs::status::Channel::Ain2Ain2 => todo!(),
                regs::status::Channel::AincomAincom => todo!(),
                regs::status::Channel::Unknown => todo!(),
            }

            // Переходим к следующему каналу
            buffer.cyclic_request.next_channel();
            buffer.cyclic_request.is_wait_conv_result = false;

            ResponseResult::ok()
        }
    }
}

/// Преобразуем полученный код с АЦП в напряжение
///
/// Напряжение выражено как доля от Vref
fn code_to_voltage(
    code: u32,
    gain: regs::configuration::Gain,
    polarity: regs::configuration::Polarity,
) -> f64 {
    let code = code as f64;
    let gain: f64 = gain.into();
    const RESOLUTION: f64 = 24_f64;

    match polarity {
        regs::configuration::Polarity::Bipolar => {
            let coef = 2_f64.powf(RESOLUTION - 1.0);
            (code / coef - 1.0) / gain
        }
        regs::configuration::Polarity::Unipolar => {
            let coef = 2_f64.powf(RESOLUTION);
            code / (coef * gain)
        }
    }
}

/// Преобразуем полученный код с АЦП в температуру
///
/// Температура выражена в Кельвинах
fn code_to_temp(code: u32) -> f64 {
    const CODE_AT_0K: f64 = 0x800000 as f64;

    const SENSITIVITY: f64 = 2815.0;

    (code as f64 - CODE_AT_0K) / SENSITIVITY
}

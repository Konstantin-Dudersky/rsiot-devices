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
    buffer::{Config, MuxConfig, RequestConfig, WriteData},
    registers,
    request_kind::RequestKind,
    Buffer,
};

/// Датчик температуры и влажности AHT10
#[derive(Clone, Debug)]
pub struct Device<TMsg>
where
    TMsg: MsgDataBound,
{
    /// Адрес зависит от AD0:
    /// - GND - 0x68
    /// - VCC - 0x69
    pub address: I2cAddress,

    /// Период чтения данных
    pub request_period: Duration,

    /// Скорость обновления данных. Чем меньше скорость, тем меньше шума в конвертированных данных.
    pub data_rate: registers::config::ConfigDr,

    /// AINp = AIN0, AINn = AIN1
    pub mux_ain0_ain1: Option<registers::config::ConfigPga>,

    /// AINp = AIN0, AINn = AIN3
    pub mux_ain0_ain3: Option<registers::config::ConfigPga>,

    /// AINp = AIN1, AINn = AIN3
    pub mux_ain1_ain3: Option<registers::config::ConfigPga>,

    /// AINp = AIN2, AINn = AIN3
    pub mux_ain2_ain3: Option<registers::config::ConfigPga>,

    /// AINp = AIN0, AINn = GND
    pub mux_ain0_gnd: Option<registers::config::ConfigPga>,

    /// AINp = AIN1, AINn = GND
    pub mux_ain1_gnd: Option<registers::config::ConfigPga>,

    /// AINp = AIN2, AINn = GND
    pub mux_ain2_gnd: Option<registers::config::ConfigPga>,

    /// AINp = AIN3, AINn = GND
    pub mux_ain3_gnd: Option<registers::config::ConfigPga>,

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
        let mut mux_config = vec![];

        if let Some(pga) = self.mux_ain0_ain1 {
            mux_config.push(MuxConfig {
                mux: registers::config::ConfigMux::Ain0Ain1,
                pga,
            });
        }
        if let Some(pga) = self.mux_ain0_ain3 {
            mux_config.push(MuxConfig {
                mux: registers::config::ConfigMux::Ain0Ain3,
                pga,
            });
        }
        if let Some(pga) = self.mux_ain1_ain3 {
            mux_config.push(MuxConfig {
                mux: registers::config::ConfigMux::Ain1Ain3,
                pga,
            });
        }
        if let Some(pga) = self.mux_ain2_ain3 {
            mux_config.push(MuxConfig {
                mux: registers::config::ConfigMux::Ain2Ain3,
                pga,
            });
        }
        if let Some(pga) = self.mux_ain0_gnd {
            mux_config.push(MuxConfig {
                mux: registers::config::ConfigMux::Ain0Gnd,
                pga,
            });
        }
        if let Some(pga) = self.mux_ain1_gnd {
            mux_config.push(MuxConfig {
                mux: registers::config::ConfigMux::Ain1Gnd,
                pga,
            });
        }
        if let Some(pga) = self.mux_ain2_gnd {
            mux_config.push(MuxConfig {
                mux: registers::config::ConfigMux::Ain2Gnd,
                pga,
            });
        }
        if let Some(pga) = self.mux_ain3_gnd {
            mux_config.push(MuxConfig {
                mux: registers::config::ConfigMux::Ain3Gnd,
                pga,
            });
        }

        // Ограничиваем период запроса минимальным временем конвертации
        let period = if self.request_period < self.data_rate.wait_time() {
            warn!("ADS1115: заданного времени опроса недостаточно для конвертирования, увеличиваем до {} мс", self.data_rate.wait_time().as_millis());
            self.data_rate.wait_time()
        } else {
            self.request_period
        };

        let periodic_requests = if mux_config.is_empty() {
            vec![]
        } else {
            vec![ConfigPeriodicRequest {
                period,
                fn_requests: |buffer: &Buffer| {
                    let mut operations = vec![
                        // читаем результат конвертации
                        Operation::WriteRead {
                            write_data: vec![registers::RegisterPointer::Conversion.into()],
                            read_size: 2,
                        },
                        // читаем конфигурацию
                        Operation::WriteRead {
                            write_data: vec![registers::RegisterPointer::Config.into()],
                            read_size: 2,
                        },
                    ];

                    if buffer.cyclic_request.conversion_completed {
                        let current_index = buffer.cyclic_request.current_index;
                        let mux = buffer.cyclic_request.mux_config[current_index].mux;
                        let pga = buffer.cyclic_request.mux_config[current_index].pga;
                        let dr = buffer.config.data_rate;

                        let new_config = registers::config::Config {
                            os: true,
                            mux,
                            pga,
                            mode: true,
                            dr,
                            comp_mode: false,
                            comp_pol: false,
                            comp_lat: false,
                            comp_que: registers::config::ConfigCompQue::Disable,
                        }
                        .encode();

                        operations.extend([
                            // записываем конфигурацию с новым каналом
                            Operation::Write {
                                write_data: vec![
                                    registers::RegisterPointer::Config.into(),
                                    new_config[0],
                                    new_config[1],
                                ],
                            },
                        ]);
                    }

                    let req1 = FieldbusRequest::new(
                        buffer.config.address,
                        RequestKind::ReadConversion,
                        operations,
                    );

                    Ok(vec![req1])
                },
            }]
        };

        let buffer_default = Buffer {
            config: Config {
                address: self.address,
                data_rate: self.data_rate,
            },
            write_data: WriteData::default(),
            cyclic_request: RequestConfig {
                mux_config,
                ..Default::default()
            },

            ..Default::default()
        };

        let device = DeviceBase {
            fn_init_requests,
            periodic_requests,
            fn_msgs_to_buffer: |_, _| (),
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
        vec![Operation::WriteRead {
            write_data: vec![registers::RegisterPointer::Conversion.into()],
            read_size: 2,
        }],
    );
    requests.push(req);

    requests
}

fn fn_buffer_to_request(_buffer: &mut Buffer) -> anyhow::Result<Vec<FieldbusRequest>> {
    let mut _requests = vec![];

    Ok(_requests)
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
            warn!("Error reading ADS1115: {}", err);
            return ResponseResult::error(err);
        }
    };

    match request_kind {
        RequestKind::Init => ResponseResult::ok_init_completed(),

        RequestKind::ReadConversion => {
            let conv_reg = registers::conversion::Conversion::decode(payload[0][0], payload[0][1]);
            let conf_reg = registers::config::Config::decode(payload[1][0], payload[1][1]);

            if let Some((mux, value)) = volts_from_raw(conv_reg, conf_reg) {
                // Преобразование завершено, сохраняем результат
                match mux {
                    registers::config::ConfigMux::Ain0Ain1 => buffer.read_data.ain0_ain1 = value,
                    registers::config::ConfigMux::Ain0Ain3 => buffer.read_data.ain0_ain3 = value,
                    registers::config::ConfigMux::Ain1Ain3 => buffer.read_data.ain1_ain3 = value,
                    registers::config::ConfigMux::Ain2Ain3 => buffer.read_data.ain2_ain3 = value,
                    registers::config::ConfigMux::Ain0Gnd => buffer.read_data.ain0_gnd = value,
                    registers::config::ConfigMux::Ain1Gnd => buffer.read_data.ain1_gnd = value,
                    registers::config::ConfigMux::Ain2Gnd => buffer.read_data.ain2_gnd = value,
                    registers::config::ConfigMux::Ain3Gnd => buffer.read_data.ain3_gnd = value,
                }

                // Увеличиваем индекс для следующего запроса
                buffer.cyclic_request.current_index = (buffer.cyclic_request.current_index + 1)
                    % buffer.cyclic_request.mux_config.len();

                buffer.cyclic_request.conversion_completed = true;
            } else {
                buffer.cyclic_request.conversion_completed = false;
            }

            ResponseResult::ok()
        }
    }
}

fn volts_from_raw(
    conv_reg: registers::conversion::Conversion,
    conf_reg: registers::config::Config,
) -> Option<(registers::config::ConfigMux, f64)> {
    if !conf_reg.os {
        warn!("ADS1115 is currently performing a conversion");
        return None;
    }

    let value = conv_reg.raw_data as f64 * conf_reg.pga.full_scale_range() / 32768.0;

    Some((conf_reg.mux, value))
}

use std::time::Duration;

use async_trait::async_trait;
use rsiot::{
    components_config::{
        i2c_master::{FieldbusRequest, FieldbusResponse, I2cAddress, Operation},
        master_device::{
            self, ConfigPeriodicRequest, DeviceBase, DeviceTrait, FieldbusDiagMsg, ResponseResult,
        },
    },
    executor::MsgBusInput,
    message::{Message, MsgDataBound},
};
use tokio::sync::mpsc;
use tracing::{info, warn};

use crate::i2c::MCF8329A::regs::ISD_CONFIG;

use super::{
    buffer::{Config, WriteData},
    regs::{self, ControlWord},
    Error,
    {request_kind::RequestKind, Buffer},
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
    ) -> Result<(), master_device::Error> {
        let periodic_requests = vec![ConfigPeriodicRequest {
            period: self.request_period,
            fn_requests: |buffer: &Buffer| {
                let mut requests = vec![];

                let req = FieldbusRequest::new(
                    buffer.config.address,
                    RequestKind::ReadAlgVariables,
                    vec![
                        ISD_CONFIG::op_read()?,
                        Operation::WriteRead {
                            write_data: ControlWord {
                                is_read_operation: true,
                                crc_en: false,
                                length: regs::REV_DRIVE_CONFIG::LENGTH,
                                address: regs::REV_DRIVE_CONFIG::ADDRESS,
                            }
                            .to_le_bytes()?,
                            read_size: regs::REV_DRIVE_CONFIG::LENGTH,
                        },
                        Operation::WriteRead {
                            write_data: ControlWord {
                                is_read_operation: true,
                                crc_en: false,
                                length: regs::MOTOR_STARTUP1::LENGTH,
                                address: regs::MOTOR_STARTUP1::ADDRESS,
                            }
                            .to_le_bytes()?,
                            read_size: regs::MOTOR_STARTUP1::LENGTH,
                        },
                        Operation::WriteRead {
                            write_data: ControlWord {
                                is_read_operation: true,
                                crc_en: false,
                                length: regs::MOTOR_STARTUP2::LENGTH,
                                address: regs::MOTOR_STARTUP2::ADDRESS,
                            }
                            .to_le_bytes()?,
                            read_size: regs::MOTOR_STARTUP2::LENGTH,
                        },
                        Operation::WriteRead {
                            write_data: ControlWord {
                                is_read_operation: true,
                                crc_en: false,
                                length: regs::CLOSED_LOOP1::LENGTH,
                                address: regs::CLOSED_LOOP1::ADDRESS,
                            }
                            .to_le_bytes()?,
                            read_size: regs::CLOSED_LOOP1::LENGTH,
                        },
                        regs::CLOSED_LOOP2::op_read()?,
                        regs::CLOSED_LOOP3::op_read()?,
                        regs::CLOSED_LOOP4::op_read()?,
                        Operation::WriteRead {
                            write_data: ControlWord {
                                is_read_operation: true,
                                crc_en: false,
                                length: regs::PIN_CONFIG::LENGTH,
                                address: regs::PIN_CONFIG::ADDRESS,
                            }
                            .to_le_bytes()?,
                            read_size: regs::PIN_CONFIG::LENGTH,
                        },
                        regs::DEVICE_CONFIG1::op_read()?,
                        regs::DEVICE_CONFIG2::op_read()?,
                        Operation::WriteRead {
                            write_data: ControlWord {
                                is_read_operation: true,
                                crc_en: false,
                                length: regs::PERI_CONFIG1::LENGTH,
                                address: regs::PERI_CONFIG1::ADDRESS,
                            }
                            .to_le_bytes()?,
                            read_size: regs::PERI_CONFIG1::LENGTH,
                        },
                        regs::GD_CONFIG1::op_read()?,
                        regs::GD_CONFIG2::op_read()?,
                        Operation::WriteRead {
                            write_data: ControlWord {
                                is_read_operation: true,
                                crc_en: false,
                                length: regs::FAULT_CONFIG1::LENGTH,
                                address: regs::FAULT_CONFIG1::ADDRESS,
                            }
                            .to_le_bytes()?,
                            read_size: regs::FAULT_CONFIG1::LENGTH,
                        },
                        Operation::WriteRead {
                            write_data: ControlWord {
                                is_read_operation: true,
                                crc_en: false,
                                length: regs::FAULT_CONFIG2::LENGTH,
                                address: regs::FAULT_CONFIG2::ADDRESS,
                            }
                            .to_le_bytes()?,
                            read_size: regs::FAULT_CONFIG2::LENGTH,
                        },
                        regs::GATE_DRIVER_FAULT_STATUS::op_read()?,
                        regs::CONTROLLER_FAULT_STATUS::op_read()?,
                        regs::ALGO_STATUS::op_read()?,
                        regs::MTR_PARAMS::op_read()?,
                        regs::ALGO_STATUS_MPET::op_read()?,
                        regs::ALGORITHM_STATE::op_read()?,
                        Operation::WriteRead {
                            write_data: ControlWord {
                                is_read_operation: true,
                                crc_en: false,
                                length: regs::FG_SPEED_FDBK::LENGTH,
                                address: regs::FG_SPEED_FDBK::ADDRESS,
                            }
                            .to_le_bytes()?,
                            read_size: regs::FG_SPEED_FDBK::LENGTH,
                        },
                        regs::BUS_CURRENT::op_read()?,
                        Operation::WriteRead {
                            write_data: ControlWord {
                                is_read_operation: true,
                                crc_en: false,
                                length: regs::PHASE_CURRENT_A::LENGTH,
                                address: regs::PHASE_CURRENT_A::ADDRESS,
                            }
                            .to_le_bytes()?,
                            read_size: regs::PHASE_CURRENT_A::LENGTH,
                        },
                        Operation::WriteRead {
                            write_data: ControlWord {
                                is_read_operation: true,
                                crc_en: false,
                                length: regs::CSA_GAIN_FEEDBACK::LENGTH,
                                address: regs::CSA_GAIN_FEEDBACK::ADDRESS,
                            }
                            .to_le_bytes()?,
                            read_size: regs::CSA_GAIN_FEEDBACK::LENGTH,
                        },
                        regs::VM_VOLTAGE::op_read()?,
                    ],
                );
                requests.push(req);

                Ok(requests)
            },
        }];

        let buffer_default = Buffer {
            config: Config {
                address: self.address,
            },
            write_data: WriteData::default(),
            ..Default::default()
        };

        let device = DeviceBase {
            fn_init_requests: |buffer| fn_init_requests(buffer).unwrap(),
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

// CLSOED_LOOP3:
// SPD_LOOP_KP: 0,
// MOTOR_BEMF_CONST: 0x13,
//
// CLOSED_LOOP4:
// SPD_LOOP_KP: 1,
// SPD_LOOP_KI: 0b1000000001,
// MAX_SPEED: 10400,
//
// GD_CONFIG1:
// CSA_GAIN: 1
//
// GD_CONFIG2:
// base_current: 410

fn fn_init_requests(buffer: &Buffer) -> Result<Vec<FieldbusRequest>, Error> {
    let mut requests = vec![];

    let req = FieldbusRequest::new(
        buffer.config.address,
        RequestKind::Init,
        vec![
            Operation::Write {
                write_data: [
                    ControlWord {
                        is_read_operation: false,
                        crc_en: false,
                        length: regs::PIN_CONFIG::LENGTH,
                        address: regs::PIN_CONFIG::ADDRESS,
                    }
                    .to_le_bytes()?,
                    regs::PIN_CONFIG {
                        SPEED_MODE: 2,
                        ..Default::default()
                    }
                    .to_le_bytes()
                    .to_vec(),
                ]
                .concat(),
            },
            Operation::Write {
                write_data: [
                    ControlWord {
                        is_read_operation: false,
                        crc_en: false,
                        length: regs::FAULT_CONFIG2::LENGTH,
                        address: regs::FAULT_CONFIG2::ADDRESS,
                    }
                    .to_le_bytes()?,
                    regs::FAULT_CONFIG2 {
                        HW_LOCK_ILIMIT_MODE: 8,
                        ..Default::default()
                    }
                    .to_le_bytes()
                    .to_vec(),
                ]
                .concat(),
            },
        ],
    );
    requests.push(req);

    Ok(requests)
}

fn fn_buffer_to_request(buffer: &mut Buffer) -> anyhow::Result<Vec<FieldbusRequest>> {
    let mut requests = vec![];

    if let Some(closed_loop2) = buffer.write_data.CLOSED_LOOP2.take() {
        let req = FieldbusRequest::new(
            buffer.config.address,
            RequestKind::WriteCLOSED_LOOP2,
            vec![closed_loop2.op_write()?, regs::CLOSED_LOOP2::op_read()?],
        );
        requests.push(req);
    }

    if let Some(closed_loop3) = buffer.write_data.CLOSED_LOOP3.take() {
        let req = FieldbusRequest::new(
            buffer.config.address,
            RequestKind::WriteCLOSED_LOOP3,
            vec![closed_loop3.op_write()?, regs::CLOSED_LOOP3::op_read()?],
        );
        requests.push(req);
    }

    if let Some(closed_loop4) = buffer.write_data.CLOSED_LOOP4.take() {
        let req = FieldbusRequest::new(
            buffer.config.address,
            RequestKind::WriteCLOSED_LOOP4,
            vec![closed_loop4.op_write()?, regs::CLOSED_LOOP4::op_read()?],
        );
        requests.push(req);
    }

    if let Some(device_config1) = buffer.write_data.DEVICE_CONFIG1.take() {
        let req = FieldbusRequest::new(
            buffer.config.address,
            RequestKind::WriteDEVICE_CONFIG1,
            vec![device_config1.op_write()?, regs::DEVICE_CONFIG1::op_read()?],
        );
        requests.push(req);
    }

    if let Some(device_config2) = buffer.write_data.DEVICE_CONFIG2.take() {
        let req = FieldbusRequest::new(
            buffer.config.address,
            RequestKind::WriteDEVICE_CONFIG2,
            vec![device_config2.op_write()?, regs::DEVICE_CONFIG2::op_read()?],
        );
        requests.push(req);
    }

    if let Some(gd_config1) = buffer.write_data.GD_CONFIG1.take() {
        let req = FieldbusRequest::new(
            buffer.config.address,
            RequestKind::WriteGD_CONFIG1,
            vec![gd_config1.op_write()?, regs::GD_CONFIG1::op_read()?],
        );
        requests.push(req);
    }

    if let Some(gd_config2) = buffer.write_data.GD_CONFIG2.take() {
        let req = FieldbusRequest::new(
            buffer.config.address,
            RequestKind::WriteGD_CONFIG2,
            vec![gd_config2.op_write()?, regs::GD_CONFIG2::op_read()?],
        );
        requests.push(req);
    }

    if let Some(algo_ctrl) = buffer.write_data.ALGO_CTRL1.take() {
        let req = FieldbusRequest::new(
            buffer.config.address,
            RequestKind::WriteALGO_CTRL1,
            vec![algo_ctrl.op_write()?, regs::ALGO_CTRL1::op_read()?],
        );
        requests.push(req);
    }

    if let Some(algo_debug) = buffer.write_data.ALGO_DEBUG1.take() {
        let req = FieldbusRequest::new(
            buffer.config.address,
            RequestKind::WriteALGO_DEBUG1,
            vec![algo_debug.op_write()?, regs::ALGO_DEBUG1::op_read()?],
        );
        requests.push(req);
    }

    if let Some(algo_debug) = buffer.write_data.ALGO_DEBUG2.take() {
        let req = FieldbusRequest::new(
            buffer.config.address,
            RequestKind::WriteALGO_DEBUG2,
            vec![algo_debug.op_write()?, regs::ALGO_DEBUG2::op_read()?],
        );
        requests.push(req);
    }

    Ok(requests)
}

fn fn_response_to_buffer(
    response: FieldbusResponse,
    buffer: &mut Buffer,
) -> anyhow::Result<ResponseResult> {
    let request_kind: RequestKind = response.request_kind.try_into()?;

    let payload = match response.payload {
        Ok(payload) => payload,
        Err(err) => {
            warn!("Error reading MCF8329A: {}", err);
            return ResponseResult::error(err);
        }
    };

    match request_kind {
        RequestKind::Init => ResponseResult::ok_init_completed(),

        RequestKind::WriteCLOSED_LOOP2 => {
            buffer.write_data.CLOSED_LOOP2 = Some(regs::CLOSED_LOOP2::from_le_bytes(&payload[1])?);
            ResponseResult::ok()
        }

        RequestKind::WriteCLOSED_LOOP3 => {
            buffer.write_data.CLOSED_LOOP3 = Some(regs::CLOSED_LOOP3::from_le_bytes(&payload[1])?);
            ResponseResult::ok()
        }

        RequestKind::WriteCLOSED_LOOP4 => {
            buffer.write_data.CLOSED_LOOP4 = Some(regs::CLOSED_LOOP4::from_le_bytes(&payload[1])?);
            ResponseResult::ok()
        }

        RequestKind::WriteDEVICE_CONFIG1 => {
            buffer.write_data.DEVICE_CONFIG1 =
                Some(regs::DEVICE_CONFIG1::from_le_bytes(&payload[1])?);
            ResponseResult::ok()
        }

        RequestKind::WriteDEVICE_CONFIG2 => {
            buffer.write_data.DEVICE_CONFIG2 =
                Some(regs::DEVICE_CONFIG2::from_le_bytes(&payload[1])?);
            ResponseResult::ok()
        }

        RequestKind::WriteGD_CONFIG1 => {
            buffer.write_data.GD_CONFIG1 = Some(regs::GD_CONFIG1::from_le_bytes(&payload[1])?);
            ResponseResult::ok()
        }

        RequestKind::WriteGD_CONFIG2 => {
            buffer.write_data.GD_CONFIG2 = Some(regs::GD_CONFIG2::from_le_bytes(&payload[1])?);
            ResponseResult::ok()
        }

        RequestKind::WriteALGO_CTRL1 => {
            buffer.write_data.ALGO_CTRL1 = Some(regs::ALGO_CTRL1::from_le_bytes(&payload[1])?);
            ResponseResult::ok()
        }

        RequestKind::WriteALGO_DEBUG1 => {
            buffer.write_data.ALGO_DEBUG1 = Some(regs::ALGO_DEBUG1::from_le_bytes(&payload[1])?);
            ResponseResult::ok()
        }

        RequestKind::WriteALGO_DEBUG2 => {
            buffer.write_data.ALGO_DEBUG2 = Some(regs::ALGO_DEBUG2::from_le_bytes(&payload[1])?);
            ResponseResult::ok()
        }

        RequestKind::ReadAlgVariables => {
            let mut index = 0;

            let isd_config = regs::ISD_CONFIG::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.ISD_CONFIG = Some(isd_config);

            let rev_drive_config = regs::REV_DRIVE_CONFIG::from_le_bytes(&payload[index])?;
            index += 1;
            info!("{:?}", rev_drive_config);
            buffer.read_data.REV_DRIVE_CONFIG = rev_drive_config;

            let motor_startup1 = regs::MOTOR_STARTUP1::from_le_bytes(&payload[index])?;
            index += 1;
            info!("{:?}", motor_startup1);
            buffer.read_data.MOTOR_STARTUP1 = motor_startup1;

            let motor_startup2 = regs::MOTOR_STARTUP2::from_le_bytes(&payload[index])?;
            index += 1;
            info!("{:?}", motor_startup2);
            buffer.read_data.MOTOR_STARTUP2 = motor_startup2;

            let closed_loop1 = regs::CLOSED_LOOP1::from_le_bytes(&payload[index])?;
            index += 1;
            info!("{:?}", closed_loop1);
            buffer.read_data.CLOSED_LOOP1 = closed_loop1;

            let closed_loop2 = regs::CLOSED_LOOP2::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.CLOSED_LOOP2 = Some(closed_loop2);

            let closed_loop3 = regs::CLOSED_LOOP3::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.CLOSED_LOOP3 = Some(closed_loop3);

            let closed_loop4 = regs::CLOSED_LOOP4::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.CLOSED_LOOP4 = Some(closed_loop4);

            let pin_config = regs::PIN_CONFIG::from_le_bytes(&payload[index])?;
            index += 1;
            info!("{:?}", pin_config);
            buffer.read_data.PIN_CONFIG = pin_config;

            let device_config1 = regs::DEVICE_CONFIG1::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.DEVICE_CONFIG1 = Some(device_config1);

            let device_config2 = regs::DEVICE_CONFIG2::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.DEVICE_CONFIG2 = Some(device_config2);

            let peri_config1 = regs::PERI_CONFIG1::from_le_bytes(&payload[index])?;
            index += 1;
            info!("{:?}", peri_config1);
            buffer.read_data.PERI_CONFIG1 = peri_config1;

            let gd_config1 = regs::GD_CONFIG1::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.GD_CONFIG1 = Some(gd_config1);

            let gd_config2 = regs::GD_CONFIG2::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.GD_CONFIG2 = Some(gd_config2);

            let fault_config1 = regs::FAULT_CONFIG1::from_le_bytes(&payload[index])?;
            index += 1;
            info!("{:?}", fault_config1);
            buffer.read_data.FAULT_CONFIG1 = fault_config1;

            let fault_config2 = regs::FAULT_CONFIG2::from_le_bytes(&payload[index])?;
            index += 1;
            info!("{:?}", fault_config2);
            buffer.read_data.FAULT_CONFIG2 = fault_config2;

            let gate_driver_fault_status =
                regs::GATE_DRIVER_FAULT_STATUS::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.GATE_DRIVER_FAULT_STATUS = Some(gate_driver_fault_status);

            let controller_fault_status =
                regs::CONTROLLER_FAULT_STATUS::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.CONTROLLER_FAULT_STATUS = Some(controller_fault_status);

            let algo_status = regs::ALGO_STATUS::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.ALGO_STATUS = Some(algo_status);

            let mtr_params = regs::MTR_PARAMS::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.MTR_PARAMS = Some(mtr_params);

            let algo_status_mpet = regs::ALGO_STATUS_MPET::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.ALGO_STATUS_MPET = Some(algo_status_mpet);

            let algorithm_state = regs::ALGORITHM_STATE::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.ALGORITHM_STATE = Some(algorithm_state);

            let fg_speed_fdbk = regs::FG_SPEED_FDBK::from_le_bytes(&payload[index])?;
            index += 1;
            info!("{:?}", fg_speed_fdbk);
            buffer.read_data.FG_SPEED_FDBK = fg_speed_fdbk;

            let bus_current = regs::BUS_CURRENT::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.BUS_CURRENT = Some(bus_current);

            let phase_current_a = regs::PHASE_CURRENT_A::from_le_bytes(&payload[index])?;
            index += 1;
            info!("{:?}", phase_current_a);
            buffer.read_data.PHASE_CURRENT_A = phase_current_a;

            let csa_gain_feedback = regs::CSA_GAIN_FEEDBACK::from_le_bytes(&payload[index])?;
            index += 1;
            info!("{:?}", csa_gain_feedback);
            buffer.read_data.CSA_GAIN_FEEDBACK = csa_gain_feedback;

            let vm_voltage = regs::VM_VOLTAGE::from_le_bytes(&payload[index])?;
            index += 1;
            buffer.read_data.VM_VOLTAGE = Some(vm_voltage);

            info!("----------------------------------------------------------------");

            ResponseResult::ok()
        }
    }
}

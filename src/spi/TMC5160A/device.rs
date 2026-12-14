use std::time::Duration;

use async_trait::async_trait;
use rsiot::{
    components_config::{
        master_device::{
            ConfigPeriodicRequest, DeviceBase, DeviceTrait, FieldbusDiagMsg, ResponseResult, Result,
        },
        spi_master::{FieldbusRequest, FieldbusResponse},
    },
    executor::MsgBusInput,
    message::{Message, MsgDataBound},
};
use tokio::sync::mpsc;
use tracing::{trace, warn};

use super::{
    buffer::{Config, DefaultData, WriteData},
    regs, DEVICE_NAME,
    {request_kind::RequestKind, Buffer},
};

/// TMC5160A
#[derive(Clone, Debug)]
pub struct Device<TMsg>
where
    TMsg: MsgDataBound,
{
    /// Период чтения данных
    pub request_period: Duration,

    /// Данные по умолчанию, записываются при запуске
    pub default_data: DefaultData,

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
            default_data: self.default_data,
            config: Config::default(),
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

fn fn_init_requests(buffer: &Buffer) -> Vec<FieldbusRequest> {
    let operations = [
        regs::IOIN::ops_read().to_vec(),
        vec![buffer.default_data.GCONG.op_write()],
        vec![buffer.default_data.DRV_CONF.op_write()],
        vec![buffer.default_data.GLOBALSCALER.op_write()],
        // Velocity dependent driver feature control register set ----------------------------------
        vec![buffer.default_data.IHOLD_IRUN.op_write()],
        vec![buffer.default_data.TPWMTHRS.op_write()],
        vec![buffer.default_data.THIGH.op_write()],
        // Ramp Generator Registers ----------------------------------------------------------------
        vec![regs::RAMPMODE { value: 0 }.op_write()],
        vec![buffer.default_data.VSTART.op_write()],
        vec![buffer.default_data.A1.op_write()],
        vec![buffer.default_data.V1.op_write()],
        vec![buffer.default_data.AMAX.op_write()],
        vec![buffer.default_data.VMAX.op_write()],
        vec![buffer.default_data.DMAX.op_write()],
        vec![buffer.default_data.D1.op_write()],
        vec![buffer.default_data.VSTOP.op_write()],
        vec![buffer.default_data.TZEROWAIT.op_write()],
        // Ramp Generator Driver Feature Control Register Set --------------------------------------
        vec![buffer.default_data.VDCMIN.op_write()],
        vec![buffer.default_data.SW_MODE.op_write()],
        // Motor Drive Registers -------------------------------------------------------------------
        vec![buffer.default_data.CHOPCONF.op_write()],
        vec![buffer.default_data.PWMCONF.op_write()],
        // vec![regs::CHOPCONF {
        //     TBL: 2,
        //     chm: false,
        //     HEND_OFFSET: 1,
        //     HSTRT_TFD: 4,
        //     TOFF: 3,
        //     ..Default::default()
        // }
        // .op_write()],
    ]
    .concat();

    // Читаем регистры при запуске
    let req_init = FieldbusRequest::new(RequestKind::Init, operations);

    vec![req_init]
}

// Основной запрос, который отправляется периодически
fn periodic_request(_buffer: &Buffer) -> anyhow::Result<Vec<FieldbusRequest>> {
    Ok(vec![
        FieldbusRequest::new(RequestKind::ReadGstat, regs::GSTAT::ops_read().to_vec()),
        FieldbusRequest::new(RequestKind::ReadIOIN, regs::IOIN::ops_read().to_vec()),
        FieldbusRequest::new(
            RequestKind::ReadOFFSETREAD,
            regs::OFFSET_READ::ops_read().to_vec(),
        ),
        FieldbusRequest::new(RequestKind::ReadTSTEP, regs::TSTEP::ops_read().to_vec()),
        FieldbusRequest::new(RequestKind::ReadXACTUAL, regs::XACTUAL::ops_read().to_vec()),
        FieldbusRequest::new(RequestKind::ReadVactual, regs::VACTUAL::ops_read().to_vec()),
        FieldbusRequest::new(
            RequestKind::ReadRAMPSTAT,
            regs::RAMP_STAT::ops_read().to_vec(),
        ),
        FieldbusRequest::new(RequestKind::ReadXLATCH, regs::XLATCH::ops_read().to_vec()),
        FieldbusRequest::new(
            RequestKind::ReadDrvStatus,
            regs::DRV_STATUS::ops_read().to_vec(),
        ),
        FieldbusRequest::new(
            RequestKind::ReadPWMSCALE,
            regs::PWM_SCALE::ops_read().to_vec(),
        ),
        FieldbusRequest::new(
            RequestKind::ReadPWMAUTO,
            regs::PWM_AUTO::ops_read().to_vec(),
        ),
        FieldbusRequest::new(
            RequestKind::ReadLOSTSTEPS,
            regs::LOST_STEPS::ops_read().to_vec(),
        ),
        // FieldbusRequest::new(
        //     RequestKind::ReadTemp,
        //     vec![
        //         Operation::Write(vec![0x13, 0x00, 0x00, 0x00, 0x00]),
        //         Operation::Read { read_size: 5 },
        //     ],
        // ),
    ])
}

fn fn_buffer_to_request(buffer: &mut Buffer) -> anyhow::Result<Vec<FieldbusRequest>> {
    let mut requests = vec![];

    if let Some(v) = buffer.write_data.GCONF.take() {
        buffer.default_data.GCONG = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.GSTAT.take() {
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.DRV_CONF.take() {
        buffer.default_data.DRV_CONF = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.GLOBALSCALER.take() {
        buffer.default_data.GLOBALSCALER = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.IHOLD_IRUN.take() {
        buffer.default_data.IHOLD_IRUN = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.TPWMTHRS.take() {
        buffer.default_data.TPWMTHRS = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.THIGH.take() {
        buffer.default_data.THIGH = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.RAMPMODE.take() {
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.XACTUAL.take() {
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.VSTART.take() {
        buffer.default_data.VSTART = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.A1.take() {
        buffer.default_data.A1 = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.V1.take() {
        buffer.default_data.V1 = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(amax) = buffer.write_data.AMAX.take() {
        buffer.default_data.AMAX = amax;
        let req: FieldbusRequest = FieldbusRequest::new(RequestKind::Write, vec![amax.op_write()]);
        requests.push(req);
    }

    if let Some(vmax) = buffer.write_data.VMAX.take() {
        buffer.default_data.VMAX = vmax;
        let req = FieldbusRequest::new(RequestKind::Write, vec![vmax.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.DMAX.take() {
        buffer.default_data.DMAX = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.D1.take() {
        buffer.default_data.D1 = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.VSTOP.take() {
        buffer.default_data.VSTOP = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.TZEROWAIT.take() {
        buffer.default_data.TZEROWAIT = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.XTARGET.take() {
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.VDCMIN.take() {
        buffer.default_data.VDCMIN = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.SW_MODE.take() {
        buffer.default_data.SW_MODE = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.RAMP_STAT.take() {
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.CHOPCONF.take() {
        buffer.default_data.CHOPCONF = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    if let Some(v) = buffer.write_data.PWMCONF.take() {
        buffer.default_data.PWMCONF = v;
        let req = FieldbusRequest::new(RequestKind::Write, vec![v.op_write()]);
        requests.push(req);
    }

    Ok(requests)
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
            warn!("Error reading {}: {}", DEVICE_NAME, err);
            return ResponseResult::error(err);
        }
    };

    match request_kind {
        RequestKind::Init => {
            let ioin = regs::IOIN::from_me_bytes(&payload[1]);
            buffer.read_data.IOIN = Some(ioin);
            if ioin.VERSION == 0x30 {
                ResponseResult::ok_init_completed()
            } else {
                ResponseResult::error("Wrong version field")
            }
        }

        RequestKind::ReadDrvStatus => {
            let drv_status = regs::DRV_STATUS::from_me_bytes(&payload[1]);
            if drv_status.0.ot
                || drv_status.0.otpw
                || drv_status.0.s2ga
                || drv_status.0.s2gb
                || drv_status.0.s2vsa
                || drv_status.0.s2vsb
            {
                warn!("{:?}", drv_status.0);
            }
            buffer.read_data.DRV_STATUS = Some(drv_status.0);
            buffer.read_data.spi_status = drv_status.1;

            ResponseResult::ok()
        }

        RequestKind::ReadGstat => {
            let gstat = regs::GSTAT::from_me_bytes(&payload[1]);
            if gstat.drv_err || gstat.uv_cp || gstat.reset {
                warn!("{:?}", gstat);
            }
            buffer.read_data.GSTAT = Some(gstat);

            ResponseResult::ok()
        }

        RequestKind::ReadIOIN => {
            let ioin = regs::IOIN::from_me_bytes(&payload[1]);
            buffer.read_data.IOIN = Some(ioin);

            if ioin.VERSION == 0x30 {
                ResponseResult::ok()
            } else {
                ResponseResult::ok_need_init()
            }
        }

        RequestKind::ReadOFFSETREAD => {
            let (offset_read, spi_status) = regs::OFFSET_READ::from_me_bytes(&payload[1]);
            buffer.read_data.spi_status = spi_status;
            buffer.read_data.OFFSET_READ = Some(offset_read);

            ResponseResult::ok()
        }

        RequestKind::ReadTSTEP => {
            let (tstep, spi_status) = regs::TSTEP::from_me_bytes(&payload[1]);
            buffer.read_data.spi_status = spi_status;
            buffer.read_data.TSTEP = Some(tstep);

            ResponseResult::ok()
        }

        RequestKind::ReadXACTUAL => {
            let (xactual, spi_status) = regs::XACTUAL::from_me_bytes(&payload[1]);
            buffer.read_data.spi_status = spi_status;
            buffer.read_data.XACTUAL = Some(xactual);

            ResponseResult::ok()
        }

        RequestKind::ReadVactual => {
            let vactual = regs::VACTUAL::from_me_bytes(&payload[1]);
            buffer.read_data.spi_status = vactual.1;
            buffer.read_data.VACTUAL = Some(vactual.0);

            ResponseResult::ok()
        }

        RequestKind::ReadRAMPSTAT => {
            let (ramp_stat, spi_status) = regs::RAMP_STAT::from_me_bytes(&payload[1]);
            buffer.read_data.spi_status = spi_status;
            buffer.read_data.RAMP_STAT = Some(ramp_stat);

            ResponseResult::ok()
        }

        RequestKind::ReadLOSTSTEPS => {
            let vactual = regs::LOST_STEPS::from_me_bytes(&payload[1]);
            buffer.read_data.spi_status = vactual.1;
            buffer.read_data.LOST_STEPS = Some(vactual.0);
            ResponseResult::ok()
        }

        RequestKind::ReadPWMSCALE => {
            let (pwm_scale, spi_status) = regs::PWM_SCALE::from_me_bytes(&payload[1]);
            buffer.read_data.spi_status = spi_status;
            buffer.read_data.PWM_SCALE = Some(pwm_scale);
            ResponseResult::ok()
        }

        RequestKind::ReadPWMAUTO => {
            let (pwm_auto, spi_status) = regs::PWM_AUTO::from_me_bytes(&payload[1]);
            buffer.read_data.spi_status = spi_status;
            buffer.read_data.PWM_AUTO = Some(pwm_auto);
            ResponseResult::ok()
        }

        RequestKind::ReadXLATCH => {
            let (xlatxh, spi_status) = regs::XLATCH::from_me_bytes(&payload[1]);
            buffer.read_data.spi_status = spi_status;
            buffer.read_data.XLATCH = Some(xlatxh);
            ResponseResult::ok()
        }

        RequestKind::ReadTemp => {
            // info!("GCONF default: {:?}", payload[1]);
            // let tstep = regs::TSTEP::from_me_bytes(&payload[1]);

            ResponseResult::ok()
        }

        RequestKind::Write => ResponseResult::ok(),
    }
}

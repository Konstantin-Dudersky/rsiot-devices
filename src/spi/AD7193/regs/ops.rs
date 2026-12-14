use std::time::Duration;

use rsiot::components_config::spi_master::Operation;

pub struct Ops {}

impl Ops {
    pub fn reset() -> Vec<Operation> {
        vec![
            Operation::Write(vec![0xFF; 7]),
            Operation::Delay(Duration::from_millis(5)),
        ]
    }

    pub fn read_status() -> Operation {
        let comm_reg = super::communication::Reg {
            read_write: super::communication::ReadWrite::Read,
            reg_address: super::communication::RegAddress::Status,
        };
        let bytes = vec![comm_reg.encode()];

        Operation::WriteRead(bytes, 1)
    }

    pub fn read_mode() -> Operation {
        let comm_reg = super::communication::Reg {
            read_write: super::communication::ReadWrite::Read,
            reg_address: super::communication::RegAddress::Mode,
        };
        let bytes = vec![comm_reg.encode()];

        Operation::WriteRead(bytes, 3)
    }

    pub fn write_mode(value: super::mode::Reg) -> Operation {
        let mut write_buffer = vec![];

        let comm_reg = super::communication::Reg {
            read_write: super::communication::ReadWrite::Write,
            reg_address: super::communication::RegAddress::Mode,
        };
        write_buffer.push(comm_reg.encode());

        let mode_reg = value.encode();
        write_buffer.extend(mode_reg);

        Operation::Write(write_buffer)
    }

    pub fn read_id() -> Operation {
        let comm_reg = super::communication::Reg {
            read_write: super::communication::ReadWrite::Read,
            reg_address: super::communication::RegAddress::Id,
        };
        let bytes = vec![comm_reg.encode()];

        Operation::WriteRead(bytes, 1)
    }

    pub fn read_configuration() -> Operation {
        let comm_reg = super::communication::Reg {
            read_write: super::communication::ReadWrite::Read,
            reg_address: super::communication::RegAddress::Configuration,
        };
        let bytes = vec![comm_reg.encode()];

        Operation::WriteRead(bytes, 3)
    }

    pub fn write_configuration(value: super::configuration::Reg) -> Operation {
        let mut write_buffer = vec![];

        let comm_reg = super::communication::Reg {
            read_write: super::communication::ReadWrite::Write,
            reg_address: super::communication::RegAddress::Configuration,
        };
        write_buffer.push(comm_reg.encode());

        let conf_reg = value.encode();
        write_buffer.extend(conf_reg);

        Operation::Write(write_buffer)
    }

    pub fn read_data() -> Operation {
        let comm_reg = super::communication::Reg {
            read_write: super::communication::ReadWrite::Read,
            reg_address: super::communication::RegAddress::Data,
        };
        let bytes = vec![comm_reg.encode()];

        Operation::WriteRead(bytes, 3)
    }

    pub fn read_data_with_status() -> Operation {
        let comm_reg = super::communication::Reg {
            read_write: super::communication::ReadWrite::Read,
            reg_address: super::communication::RegAddress::Data,
        };
        let bytes = vec![comm_reg.encode()];

        Operation::WriteRead(bytes, 4)
    }

    pub fn read_gpocon() -> Operation {
        let comm_reg = super::communication::Reg {
            read_write: super::communication::ReadWrite::Read,
            reg_address: super::communication::RegAddress::Gpocon,
        };
        let bytes = vec![comm_reg.encode()];

        Operation::WriteRead(bytes, 1)
    }

    pub fn read_offset() -> Operation {
        let comm_reg = super::communication::Reg {
            read_write: super::communication::ReadWrite::Read,
            reg_address: super::communication::RegAddress::Offset,
        };
        let bytes = vec![comm_reg.encode()];

        Operation::WriteRead(bytes, 3)
    }

    pub fn write_gpocon(value: super::gpocon::Reg) -> Operation {
        let mut write_buffer = vec![];

        let comm_reg = super::communication::Reg {
            read_write: super::communication::ReadWrite::Write,
            reg_address: super::communication::RegAddress::Gpocon,
        };
        write_buffer.push(comm_reg.encode());

        let gpocon_reg = value.encode();
        write_buffer.push(gpocon_reg);

        Operation::Write(write_buffer)
    }

    pub fn read_fullscale() -> Operation {
        let comm_reg = super::communication::Reg {
            read_write: super::communication::ReadWrite::Read,
            reg_address: super::communication::RegAddress::FullScale,
        };
        let bytes = vec![comm_reg.encode()];

        Operation::WriteRead(bytes, 3)
    }
}

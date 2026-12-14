use rsiot::components_config::master_device::Error;
use strum::FromRepr;

/// Виды запросов
#[allow(non_camel_case_types)]
#[derive(FromRepr)]
pub enum RequestKind {
    Init,
    ReadAlgVariables,
    WriteCLOSED_LOOP2,
    WriteCLOSED_LOOP3,
    WriteCLOSED_LOOP4,
    WriteDEVICE_CONFIG1,
    WriteDEVICE_CONFIG2,
    WriteGD_CONFIG1,
    WriteGD_CONFIG2,
    WriteALGO_CTRL1,
    WriteALGO_DEBUG1,
    WriteALGO_DEBUG2,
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

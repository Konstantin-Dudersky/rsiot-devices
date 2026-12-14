use rsiot::components_config::master_device;

#[allow(missing_docs)]
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid length ({0}) of data in control word")]
    InvalidLengthInConrolWord(usize),

    #[error("Invalid length for register decode. Register: {register}, current length: {current_length}, expected length: {expected_length}")]
    InvalidLengthForDecode {
        register: &'static str,
        current_length: usize,
        expected_length: usize,
    },

    #[error("Unknown algorithm state value: {0:#X}")]
    UnknownAlgorithmState(u16),
}

impl From<Error> for master_device::Error {
    fn from(error: Error) -> Self {
        Self::SpecificDeviceError(error.to_string())
    }
}

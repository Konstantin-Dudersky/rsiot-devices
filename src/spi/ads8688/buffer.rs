use rsiot::components_config::master_device::BufferBound;

/// Буфер данных
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Buffer {}

impl BufferBound for Buffer {}

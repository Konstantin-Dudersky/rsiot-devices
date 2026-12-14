//! Библиотека драйверов устройств для работы с rsiot

#![warn(clippy::unwrap_used)]
#![warn(missing_docs)]

pub mod i2c;
pub mod spi;

#[macro_export]
macro_rules! impl_from {
    ($src:ty => $($ty:ty),+ $(,)?) => {
        $(
            impl From<&$src> for $ty {
                fn from(value: &$src) -> Self {
                    Self::from(*value)
                }
            }
        )+
    };
}

#[macro_export]
macro_rules! impl_try_from {
    ($src:ty => $($ty:ty),+ $(,)? ; Error = $err:ty $(,)?) => {
        $(
            impl TryFrom<&$src> for $ty {
                type Error = $err;

                fn try_from(value: &$src) -> Result<Self, Self::Error> {
                    Self::try_from(*value)
                }
            }
        )+
    };
}

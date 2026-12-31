/// Error type combining SPI and Pin errors for utility
#[derive(Debug)]
pub enum HalError {
    InvalidConfig,
    InvalidSpiMode,
    NoPin,
    NoDriver,

    #[cfg(feature = "hal-cp2130")]
    Cp2130(driver_cp2130::Error),

    #[cfg(all(feature = "hal-linux", target_os = "linux"))]
    Io(std::io::ErrorKind),

    #[cfg(all(feature = "hal-linux", target_os = "linux"))]
    Sysfs(linux_embedded_hal::sysfs_gpio::Error),

    #[cfg(all(feature = "hal-linux", target_os = "linux"))]
    SysfsPin(linux_embedded_hal::SysfsPinError),

    #[cfg(all(feature = "hal-linux", target_os = "linux"))]
    Spi(linux_embedded_hal::SPIError),
}

impl HalError {
    /// Check whether the HalError contains an underlying error type
    pub fn is_inner(&self) -> bool {
        use HalError::*;

        !matches!(self, InvalidConfig | InvalidSpiMode | NoPin | NoDriver)
    }

    /// Check whether the HalError signals no pin is available
    pub fn is_no_pin(&self) -> bool {
        use HalError::*;

        matches!(self, NoPin)
    }
}

#[cfg(feature = "hal-cp2130")]
impl From<driver_cp2130::Error> for HalError {
    fn from(e: driver_cp2130::Error) -> Self {
        Self::Cp2130(e)
    }
}

#[cfg(all(feature = "hal-linux", target_os = "linux"))]
impl From<std::io::Error> for HalError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e.kind())
    }
}

#[cfg(all(feature = "hal-linux", target_os = "linux"))]
impl From<linux_embedded_hal::SysfsPinError> for HalError {
    fn from(e: linux_embedded_hal::SysfsPinError) -> Self {
        Self::SysfsPin(e)
    }
}

#[cfg(all(feature = "hal-linux", target_os = "linux"))]
impl From<linux_embedded_hal::sysfs_gpio::Error> for HalError {
    fn from(e: linux_embedded_hal::sysfs_gpio::Error) -> Self {
        Self::Sysfs(e)
    }
}

#[cfg(all(feature = "hal-linux", target_os = "linux"))]
impl From<linux_embedded_hal::SPIError> for HalError {
    fn from(e: linux_embedded_hal::SPIError) -> Self {
        Self::Spi(e)
    }
}

#[cfg(all(feature = "hal-linux", target_os = "linux"))]
type BusDeviceError = embedded_hal_bus::spi::DeviceError<
    linux_embedded_hal::SPIError,
    linux_embedded_hal::SysfsPinError,
>;

#[cfg(all(feature = "hal-linux", target_os = "linux"))]
impl From<BusDeviceError> for HalError {
    fn from(e: BusDeviceError) -> Self {
        match e {
            BusDeviceError::Spi(e) => Self::Spi(e),
            BusDeviceError::Cs(e) => Self::SysfsPin(e),
        }
    }
}

impl embedded_hal::spi::Error for HalError {
    fn kind(&self) -> embedded_hal::spi::ErrorKind {
        embedded_hal::spi::ErrorKind::Other
    }
}

impl embedded_hal::digital::Error for HalError {
    fn kind(&self) -> embedded_hal::digital::ErrorKind {
        embedded_hal::digital::ErrorKind::Other
    }
}

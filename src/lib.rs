//! Embedded driver helper package
//!
//! This provides a set of traits (`PrefixRead`, `PrefixWrite`, `Busy`, `Ready`, `Reset`) and a combined
//! [`Hal`] trait that map to the common requirements of SPI peripheral drivers, built on
//! `embedded_hal::spi::SpiDevice`. Chip select is always managed by the `SpiDevice` implementation.
//!
//! A [`wrapper::Wrapper`] type is provided to combine an `SpiDevice` with reset / busy / ready pins
//! and a delay to provide these traits, as well as a set of helpers for C compatibility enabled with
//! the `ffi` feature, a basic mocking adaptor enabled with the `mock` feature, and a `hal` module
//! abstracting over linux and CP2130 SPI implementations for writing driver utilities.

#![cfg_attr(not(feature = "hal"), no_std)]

#[cfg(feature = "mock")]
extern crate std;

#[cfg(feature = "mock")]
pub mod mock;

#[cfg(feature = "ffi")]
pub mod ffi;

#[cfg(feature = "hal")]
pub mod hal;

pub mod wrapper;

/// HAL trait abstracts commonly required functions for SPI peripherals
pub trait Hal<E>:
    PrefixWrite<Error = E>
    + PrefixRead<Error = E>
    + embedded_hal::spi::SpiDevice<u8, Error = E>
    + Busy<Error = E>
    + Ready<Error = E>
    + Reset<Error = E>
    + embedded_hal::delay::DelayNs
{
}

/// Default HAL trait impl over component traits
impl<T, E> Hal<E> for T where
    T: PrefixWrite<Error = E>
        + PrefixRead<Error = E>
        + embedded_hal::spi::SpiDevice<u8, Error = E>
        + Busy<Error = E>
        + Ready<Error = E>
        + Reset<Error = E>
        + embedded_hal::delay::DelayNs
{
}

/// PrefixRead trait provides a higher level, write then read function
pub trait PrefixRead {
    type Error;

    /// Read writes the prefix buffer then reads into the input buffer
    /// Note that the values of the input buffer will also be output, because, SPI...
    fn prefix_read(&mut self, prefix: &[u8], data: &mut [u8]) -> Result<(), Self::Error>;
}

/// PrefixWrite trait provides a higher level, write then write function
pub trait PrefixWrite {
    type Error;

    /// Write writes the prefix buffer then writes the output buffer
    fn prefix_write(&mut self, prefix: &[u8], data: &[u8]) -> Result<(), Self::Error>;
}

/// Transaction enum defines possible SPI transactions
/// Re-exported from embedded-hal
pub type Transaction<'a> = embedded_hal::spi::Operation<'a, u8>;

/// Busy trait for peripherals that support a busy signal
pub trait Busy {
    type Error;

    /// Returns the busy pin state if bound
    fn get_busy(&mut self) -> Result<PinState, Self::Error>;
}

/// Reset trait for peripherals that have a reset or shutdown pin
pub trait Reset {
    type Error;

    /// Set the reset pin state if available
    fn set_reset(&mut self, state: PinState) -> Result<(), Self::Error>;
}

/// Ready trait for peripherals that support a ready signal (or IRQ)
pub trait Ready {
    type Error;

    /// Returns the busy pin state if bound
    fn get_ready(&mut self) -> Result<PinState, Self::Error>;
}

/// PinState enum used for busy indication
#[derive(Debug, Clone, PartialEq)]
pub enum PinState {
    Low,
    High,
}

use embedded_hal::spi::{Operation, SpiDevice};

/// Automatic `driver_pal::PrefixWrite` implementation for objects implementing `embedded_hal::spi::SpiDevice`.
impl<T> PrefixWrite for T
where
    T: SpiDevice<u8>,
    <T as embedded_hal::spi::ErrorType>::Error: core::fmt::Debug,
{
    type Error = <T as embedded_hal::spi::ErrorType>::Error;

    /// Write data with the specified prefix
    fn prefix_write(&mut self, prefix: &[u8], data: &[u8]) -> Result<(), Self::Error> {
        let mut ops = [Operation::Write(prefix), Operation::Write(data)];

        self.transaction(&mut ops)?;

        Ok(())
    }
}

/// Automatic `driver_pal::PrefixRead` implementation for objects implementing `embedded_hal::spi::SpiDevice`.
impl<T> PrefixRead for T
where
    T: SpiDevice<u8>,
    <T as embedded_hal::spi::ErrorType>::Error: core::fmt::Debug,
{
    type Error = <T as embedded_hal::spi::ErrorType>::Error;

    /// Read data with the specified prefix
    fn prefix_read(&mut self, prefix: &[u8], data: &mut [u8]) -> Result<(), Self::Error> {
        let mut ops = [Operation::Write(prefix), Operation::TransferInPlace(data)];

        self.transaction(&mut ops)?;

        Ok(())
    }
}

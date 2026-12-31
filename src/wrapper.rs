//! SPI device wrapper implementation
//! This provides a `Wrapper` type that is generic over an `embedded_hal::spi::SpiDevice`
//! and reset / busy / ready pins to provide the `driver_pal` helper traits.
//!
//! Chip select is managed by the `SpiDevice` implementation, not by this wrapper.

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal::spi::{Operation, SpiDevice};

use crate::{Busy, PinState, Ready, Reset};

/// Wrapper combines an SPI device with reset, busy, and ready pins and a delay
pub struct Wrapper<Spi, BusyPin, ReadyPin, ResetPin, Delay> {
    spi: Spi,

    reset: ResetPin,

    busy: BusyPin,
    ready: ReadyPin,

    delay: Delay,
}

impl<Spi, BusyPin, ReadyPin, ResetPin, Delay> Wrapper<Spi, BusyPin, ReadyPin, ResetPin, Delay>
where
    Spi: SpiDevice<u8>,
{
    /// Create a new wrapper over the provided SPI device and pins
    pub fn new(spi: Spi, reset: ResetPin, busy: BusyPin, ready: ReadyPin, delay: Delay) -> Self {
        Self {
            spi,
            reset,
            busy,
            ready,
            delay,
        }
    }

    /// Explicitly fetch the inner spi device
    pub fn inner_spi(&mut self) -> &mut Spi {
        &mut self.spi
    }
}

impl<Spi, BusyPin, ReadyPin, ResetPin, Delay> embedded_hal::spi::ErrorType
    for Wrapper<Spi, BusyPin, ReadyPin, ResetPin, Delay>
where
    Spi: embedded_hal::spi::ErrorType,
{
    type Error = <Spi as embedded_hal::spi::ErrorType>::Error;
}

/// `SpiDevice` implementation forwarding to the inner SPI device (which manages CS)
impl<Spi, BusyPin, ReadyPin, ResetPin, Delay> SpiDevice<u8>
    for Wrapper<Spi, BusyPin, ReadyPin, ResetPin, Delay>
where
    Spi: SpiDevice<u8>,
{
    fn transaction(&mut self, operations: &mut [Operation<'_, u8>]) -> Result<(), Self::Error> {
        self.spi.transaction(operations)
    }

    fn read(&mut self, data: &mut [u8]) -> Result<(), Self::Error> {
        self.spi.read(data)
    }

    fn write(&mut self, data: &[u8]) -> Result<(), Self::Error> {
        self.spi.write(data)
    }

    fn transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Self::Error> {
        self.spi.transfer(read, write)
    }

    fn transfer_in_place(&mut self, data: &mut [u8]) -> Result<(), Self::Error> {
        self.spi.transfer_in_place(data)
    }
}

/// Reset pin implementation for inner objects implementing `Reset`
impl<Spi, BusyPin, ReadyPin, ResetPin, Delay> Reset
    for Wrapper<Spi, BusyPin, ReadyPin, ResetPin, Delay>
where
    ResetPin: OutputPin,
{
    type Error = <ResetPin as embedded_hal::digital::ErrorType>::Error;

    /// Set the reset pin state
    fn set_reset(&mut self, state: PinState) -> Result<(), Self::Error> {
        match state {
            PinState::High => self.reset.set_high()?,
            PinState::Low => self.reset.set_low()?,
        };
        Ok(())
    }
}

/// Busy pin implementation for inner objects implementing `Busy`
impl<Spi, BusyPin, ReadyPin, ResetPin, Delay> Busy
    for Wrapper<Spi, BusyPin, ReadyPin, ResetPin, Delay>
where
    BusyPin: InputPin,
{
    type Error = <BusyPin as embedded_hal::digital::ErrorType>::Error;

    /// Fetch the busy pin state
    fn get_busy(&mut self) -> Result<PinState, Self::Error> {
        match self.busy.is_high()? {
            true => Ok(PinState::High),
            false => Ok(PinState::Low),
        }
    }
}

/// Ready pin implementation for inner object implementing `Ready`
impl<Spi, BusyPin, ReadyPin, ResetPin, Delay> Ready
    for Wrapper<Spi, BusyPin, ReadyPin, ResetPin, Delay>
where
    ReadyPin: InputPin,
{
    type Error = <ReadyPin as embedded_hal::digital::ErrorType>::Error;

    /// Fetch the ready pin state
    fn get_ready(&mut self) -> Result<PinState, Self::Error> {
        match self.ready.is_high()? {
            true => Ok(PinState::High),
            false => Ok(PinState::Low),
        }
    }
}

impl<Spi, BusyPin, ReadyPin, ResetPin, Delay> DelayNs
    for Wrapper<Spi, BusyPin, ReadyPin, ResetPin, Delay>
where
    Delay: DelayNs,
{
    fn delay_ns(&mut self, ns: u32) {
        self.delay.delay_ns(ns)
    }
}

#[cfg(all(test, feature = "mock"))]
mod test {
    use std::vec;

    use super::*;
    use crate::mock::{Mock, MockTransaction};

    /// SPI operations are forwarded to the inner device with no extra (CS) pin activity
    #[test]
    fn wrapper_forwards_to_inner() {
        let mut m = Mock::new();
        let (spi, reset, busy, ready, delay) = (m.spi(), m.pin(), m.pin(), m.pin(), m.delay());

        let data = vec![0xAA, 0xBB];

        m.expect(vec![
            MockTransaction::write(&spi, data.clone()),
            MockTransaction::set_low(&reset),
            MockTransaction::is_high(&busy, true),
            MockTransaction::is_high(&ready, false),
            MockTransaction::delay_ms(2),
        ]);

        let mut w = Wrapper::new(spi, reset, busy, ready, delay);

        w.write(&data).expect("write failure");
        w.set_reset(PinState::Low).expect("reset failure");
        assert_eq!(w.get_busy().expect("busy failure"), PinState::High);
        assert_eq!(w.get_ready().expect("ready failure"), PinState::Low);
        w.delay_ms(2);

        m.finalise();
    }
}

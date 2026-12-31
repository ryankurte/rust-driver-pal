# driver-pal

A helper package for rust-embedded driver traits and implementations to assist with constructing drivers for embedded devices, currently focussed on SPI with the intent to extend this to support I2C in the future.
Previously known as `embedded-spi`, new releases at [crates.io/crates/driver-pal](https://crates.io/crates/driver-pal). 

Built on [embedded-hal](https://crates.io/crates/embedded-hal) `1.0`. Chip select is always owned by the `embedded_hal::spi::SpiDevice` implementation, this crate does not manage CS itself.

This provides:

- `PrefixRead` / `PrefixWrite` helpers, implemented for any `SpiDevice`
- `Busy`, `Ready` and `Reset` traits for the control pins commonly found on SPI peripherals
- a `Hal` trait combining the above with `SpiDevice` and `DelayNs` for drivers to be generic over
- a `Wrapper` type combining an `SpiDevice` with reset / busy / ready pins and a delay
- a `hal` module that abstracts over a number of SPI implementations (and provides `clap` / `serde` configuration) to assist with writing driver utilities
- a `mock` helper for testing drivers based on this
- a set of compatibility shims for C FFI use with dependency injected drivers


## Status

[![GitHub tag](https://img.shields.io/github/tag/ryankurte/rust-driver-pal.svg)](https://github.com/ryankurte/rust-driver-pal)
[![Build Status](https://github.com/ryankurte/rust-driver-pal/actions/workflows/rust.yml/badge.svg)](https://github.com/ryankurte/rust-driver-pal/actions/workflows/rust.yml)
[![Crates.io](https://img.shields.io/crates/v/driver-pal.svg)](https://crates.io/crates/driver-pal)
[![Docs.rs](https://docs.rs/driver-pal/badge.svg)](https://docs.rs/driver-pal)

[Open Issues](https://github.com/ryankurte/rust-driver-pal/issues)


## Features

| Feature      | Default | Description |
|--------------|---------|-------------|
| `mock`       | yes     | Mock SPI / pin / delay implementations for driver tests (requires `std`) |
| `hal`        | yes     | `hal` module with device configuration and loading for driver utilities (requires `std`) |
| `hal-linux`  | yes     | Linux `spidev` / sysfs GPIO backend for `hal`. Only takes effect on linux targets, a no-op elsewhere |
| `hal-cp2130` | yes     | [CP2130](https://crates.io/crates/driver-cp2130) USB-SPI bridge backend for `hal` (requires `libusb`) |
| `ffi`        | no      | C FFI compatibility shims |

For `no_std` use, disable default features:

```toml
[dependencies]
driver-pal = { version = "0.10", default-features = false }
```

The minimum supported rust version is `1.85`.

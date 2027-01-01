//! # Binary: binary-specific initialization and build logic
//!
//! ## Contract
//!
//! - Declares the `Build`, `Main` and `BinaryConfig` children.
//! - `BinaryConfig::BinaryConfiguration::new() -> Self` / `Default`: builds the
//!   `grove` configuration with `CARGO_PKG_VERSION` and `debug` set from
//!   `cfg!(debug_assertions)`.
//! - `BinaryConfig::BinaryConfiguration::WithVerbose(<Flag>) -> Self` and
//!   `WithDebug(<Flag>) -> Self`: set the flag and return the config.
//!
//! ## Limits
//!
//! - Does not parse arguments, start the host or perform exit handling; `Main`
//!   owns startup and exit.

pub mod Build;

pub mod BinaryConfig;

pub mod Main;

#[cfg(test)]
mod Test;

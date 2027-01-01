//! # Binary::Test: the binary configuration tests
//!
//! ## Contract
//!
//! - Covers `BinaryConfig::BinaryConfiguration::default` and the `WithVerbose`/`WithDebug`
//!   builders.
//! - Leaves: `TestBinaryConfigDefault`, `TestBinaryConfigBuilder`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Does not parse arguments or start a host.

/// The default binary config names the host and starts non-verbose.
mod TestBinaryConfigDefault;

/// The builders set the verbose and debug flags.
mod TestBinaryConfigBuilder;

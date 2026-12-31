//! # Binary::Main::MainResult: the binary's result type
//!
//! ## Contract
//!
//! - `Type<<T>>`: alias for `anyhow::Result<T>`.
//!
//! ## Limits
//!
//! - Does not constrain the error type or print errors; callers decide how
//!   failures are reported.

/// Result type returned by the Grove binary entry point.
pub type MainMainResult<T> = anyhow::Result<T>;

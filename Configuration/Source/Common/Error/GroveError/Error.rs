//! # Common::Error::GroveError::Error: standard error marker
//!
//! ## Contract
//!
//! - Implements `std::error::Error` for `Enum`.
//!
//! ## Limits
//!
//! - Empty impl; `Display` and `From` own the behaviour.

impl std::error::Error for ErrorGroveErrorEnum {}

use super::ErrorGroveErrorEnum;

//! # Common::Error::GroveError::Error: standard error marker
//!
//! ## Contract
//!
//! - Implements `std::error::Error` for `Enum`.
//!
//! ## Limits
//!
//! - Empty impl; `Display` and `From` own the behaviour.

use super::Enum;

impl std::error::Error for Enum {}

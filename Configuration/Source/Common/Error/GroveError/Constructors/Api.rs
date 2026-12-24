//! # Common::Error::GroveError::Constructors::Api: API error constructors
//!
//! ## Contract
//!
//! - Declares `CreateAPIError`, `CreateInvalidArgument`, `CreateNotImplemented`
//!   and `Timeout`.
//! - `MUST NOT` define a constructor in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its constructor.

pub mod CreateAPIError;

pub mod CreateInvalidArgument;

pub mod CreateNotImplemented;

pub mod Timeout;

//! # Host::Runtime::Activation::Event::ActivationEvent::ImplFromStr: the `FromStr` trait
//!
//! ## Contract
//!
//! - `std::str::FromStr::from_str` delegates to `Enum::FromStr`; it never fails
//!   on an unrecognised string.
//!
//! ## Limits
//!
//! - Keeps the `anyhow::Error` error type of the inherent parser.

impl std::str::FromStr for EventActivationEvent {

	type Err = anyhow::Error;

	fn from_str(s:&str) -> Result<Self, Self::Err> { Self::FromStr(s) }
}

use anyhow::Result;

use super::EventActivationEvent;

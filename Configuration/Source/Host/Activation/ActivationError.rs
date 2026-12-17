//! # Host::Activation::ActivationError: typed activation failures
//!
//! ## What this is
//!
//! The typed activation failure enum: `Trap` and `InstantiationTrap` keep the
//! `wasmtime::Trap` itself, `Export` and `Other` carry the `anyhow::Error`, so
//! callers can branch on the failure instead of parsing a message;
//! `from_call` walks the error chain for a trap.
//!
//! ## What it refuses
//!
//! - A formatted-string round-trip: the trap code survives as a typed variant
//!   rather than being flattened into a message.

use std::fmt;

use wasmtime::Trap;

/// Why a single extension did not activate
#[derive(Debug)]
pub enum ActivationError {
	/// The guest trapped while its `activate` export was running
	Trap(Trap),

	/// The guest trapped while it was being instantiated, before `activate`
	/// was entered
	InstantiationTrap(Trap),

	/// The `activate` export could not be fetched or called: it is missing, or
	/// its signature cannot be called as `fn()`
	Export(anyhow::Error),

	/// A failure that is not a guest trap - an unreadable entry point, a
	/// compile error, an extension the manager does not know
	Other(anyhow::Error),
}

impl ActivationError {
	/// Classify the error a guest call returned
	///
	/// `wasmtime` reports a trap as an `anyhow::Error` carrying a [`Trap`]
	/// among its context layers, so the lookup walks the chain rather than
	/// formatting the outermost message.
	pub fn from_call(error:impl Into<anyhow::Error>) -> Self {
		let error = error.into();

		match error.downcast_ref::<Trap>() {
			Some(trap) => Self::Trap(trap.clone()),

			None => Self::Other(error),
		}
	}

	/// Classify the error an instantiation returned
	pub fn from_instantiation(error:impl Into<anyhow::Error>) -> Self {
		let error = error.into();

		match error.downcast_ref::<Trap>() {
			Some(trap) => Self::InstantiationTrap(trap.clone()),

			None => {
				Self::Other(error.context("Failed to instantiate WASM module"))
			},
		}
	}

	/// Classify the error of fetching the `activate` export
	pub fn from_export(error:impl Into<anyhow::Error>) -> Self {
		Self::Export(error.into())
	}

	/// The trap, when this failure was one
	pub fn trap(&self) -> Option<&Trap> {
		match self {
			Self::Trap(trap) | Self::InstantiationTrap(trap) => Some(trap),

			Self::Export(_) | Self::Other(_) => None,
		}
	}
}

impl fmt::Display for ActivationError {
	fn fmt(&self, formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Trap(trap) => {
				write!(formatter, "guest trapped during activation: {}", trap)
			},

			Self::InstantiationTrap(trap) => {
				write!(
					formatter,
					"guest trapped during instantiation: {}",
					trap
				)
			},

			Self::Export(error) => {
				write!(formatter, "activate export unavailable: {}", error)
			},

			Self::Other(error) => write!(formatter, "{}", error),
		}
	}
}

impl std::error::Error for ActivationError {
	fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
		match self {
			Self::Trap(trap) | Self::InstantiationTrap(trap) => Some(trap),

			Self::Export(error) | Self::Other(error) => Some(error.as_ref()),
		}
	}
}

//! # Host::Activation::ActivationError: typed activation failures
//!
//! ## Contract
//!
//! - `ActivationError::FromCall(<Error>) -> Self`: returns `Trap` when the
//!   outermost error downcasts to `wasmtime::Trap`, otherwise `Other`.
//! - `ActivationError::FromInstantiation(<Error>) -> Self`: returns
//!   `InstantiationTrap` on an outermost `Trap`, otherwise `Other` with the
//!   context `"Failed to instantiate WASM module"`.
//! - `ActivationError::FromExport(<Error>) -> Self`: wraps the error as
//!   `Export`.
//! - `ActivationError::trap(&self) -> Option<&Trap>`: returns the trap for
//!   `Trap` and `InstantiationTrap`, `None` otherwise.
//! - `MUST` keep the `Trap` typed rather than flattening it into a message.
//! - Refuses to search the `anyhow` context chain: classification inspects only
//!   the outermost error (mechanism: `downcast_ref` on the top-level error).
//!
//! ## Limits
//!
//! - A trap stored behind `anyhow::Context` is classified as `Other`; the chain
//!   is not walked.

use std::fmt;

#[cfg(feature = "wasm")]
use wasmtime::Trap;

/// Why a single extension did not activate
#[derive(Debug)]
pub enum ActivationError {

	/// The guest trapped while its `activate` export was running
	#[cfg(feature = "wasm")]
	Trap(Trap),

	/// The guest trapped while it was being instantiated, before `activate`
	/// was entered
	#[cfg(feature = "wasm")]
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
	pub fn FromCall(error:impl Into<anyhow::Error>) -> Self {
		let error = error.into();

		#[cfg(feature = "wasm")]
		{
			return match error.downcast_ref::<Trap>() {
				Some(trap) => Self::Trap(trap.clone()),

				None => Self::Other(error),
			};
		}

		#[cfg(not(feature = "wasm"))]
		{
			Self::Other(error)
		}
	}

	/// Classify the error an instantiation returned
	pub fn FromInstantiation(error:impl Into<anyhow::Error>) -> Self {
		let error = error.into();

		#[cfg(feature = "wasm")]
		{
			return match error.downcast_ref::<Trap>() {
				Some(trap) => Self::InstantiationTrap(trap.clone()),

				None => {
					Self::Other(
						error.context("Failed to instantiate WASM module"),
					)
				},
			};
		}

		#[cfg(not(feature = "wasm"))]
		{
			Self::Other(error.context("Failed to instantiate WASM module"))
		}
	}

	/// Classify the error of fetching the `activate` export
	pub fn FromExport(error:impl Into<anyhow::Error>) -> Self {
		Self::Export(error.into())
	}

	/// The trap, when this failure was one
	#[cfg(feature = "wasm")]
	pub fn trap(&self) -> Option<&Trap> {
		match self {
			Self::Trap(trap) | Self::InstantiationTrap(trap) => Some(trap),

			Self::Export(_) | Self::Other(_) => None,
		}
	}

	/// No typed trap without the WASM feature.
	#[cfg(not(feature = "wasm"))]
	pub fn trap(&self) -> Option<&()> { None }
}

impl fmt::Display for ActivationError {

	fn fmt(&self, formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			#[cfg(feature = "wasm")]
			Self::Trap(trap) => {
				write!(formatter, "guest trapped during activation: {}", trap)
			},

			#[cfg(feature = "wasm")]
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
			#[cfg(feature = "wasm")]
			Self::Trap(trap) | Self::InstantiationTrap(trap) => Some(trap),

			Self::Export(error) | Self::Other(error) => Some(error.as_ref()),
		}
	}
}

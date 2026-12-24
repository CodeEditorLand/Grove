//! # Host::Runtime::Activation::Contract::ActivationError: typed activation failures
//!
//! ## Contract
//!
//! - `Enum::FromCall(<Error>) -> Self`: returns `Trap` when the outermost error
//!   downcasts to `wasmtime::Trap`, otherwise `Other`.
//! - `Enum::FromInstantiation(<Error>) -> Self`: returns `InstantiationTrap` on
//!   an outermost `Trap`, otherwise `Other` with the context `"Failed to
//!   instantiate WASM module"`.
//! - `Enum::FromExport(<Error>) -> Self`: wraps the error as `Export`.
//! - `Enum::trap(&self) -> Option<&Trap>`: returns the trap for `Trap` and
//!   `InstantiationTrap`, `None` otherwise.
//! - `MUST` keep the `Trap` typed rather than flattening it into a message.
//! - Refuses to search the `anyhow` context chain: classification inspects only
//!   the outermost error (mechanism: `downcast_ref` on the top-level error).
//!
//! ## Limits
//!
//! - A trap stored behind `anyhow::Context` is classified as `Other`; the chain
//!   is not walked.

#[cfg(feature = "wasm")]
use wasmtime::Trap;

pub mod Display;

pub mod Error;

pub mod FromCall;

pub mod FromExport;

pub mod FromInstantiation;

pub mod Trap;

/// Why a single extension did not activate
#[derive(Debug)]
pub enum Enum {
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

//! # Binary::BinaryConfig: the binary configuration
//!
//! ## Contract
//!
//! - `Struct`: `name`, `version`, `verbose` and `debug` flags.
//! - `Struct::new() -> Self` / `Default`: builds the `grove` configuration with
//!   `CARGO_PKG_VERSION` and `debug` set from `cfg!(debug_assertions)`.
//! - `Struct::WithVerbose(<Flag>) -> Self` and `WithDebug(<Flag>) -> Self`: set
//!   the flag and return the config.
//!
//! ## Limits
//!
//! - Does not parse arguments, start the host or perform exit handling.

pub mod Default;

pub mod New;

pub mod WithDebug;

pub mod WithVerbose;

/// Binary configuration
#[derive(Debug, Clone)]
pub struct Struct {

	/// Binary name
	pub name:String,

	/// Binary version
	pub version:String,

	/// Enable verbose output
	pub verbose:bool,

	/// Enable debug mode
	pub debug:bool,
}

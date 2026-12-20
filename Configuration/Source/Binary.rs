//! # Binary: binary-specific initialization and build logic
//!
//! ## Contract
//!
//! - Declares the `Build` and `Main` children.
//! - `BinaryConfig::new() -> Self` / `Default`: builds the `grove`
//!   configuration with `CARGO_PKG_VERSION` and `debug` set from
//!   `cfg!(debug_assertions)`.
//! - `WithVerbose(<Flag>) -> Self` and `WithDebug(<Flag>) -> Self`: set the
//!   flag and return the config.
//!
//! ## Limits
//!
//! - Does not parse arguments, start the host or perform exit handling; `Main`
//!   owns startup and exit.

pub mod Build;

pub mod Main;

/// Binary configuration
#[derive(Debug, Clone)]
pub struct BinaryConfig {

	/// Binary name
	pub name:String,

	/// Binary version
	pub version:String,

	/// Enable verbose output
	pub verbose:bool,

	/// Enable debug mode
	pub debug:bool,
}

impl BinaryConfig {

	/// Create a new binary configuration
	pub fn new() -> Self {
		Self {
			debug:cfg!(debug_assertions),

			name:"grove".to_string(),

			verbose:false,

			version:env!("CARGO_PKG_VERSION").to_string(),
		}
	}

	/// Set verbose mode
	pub fn WithVerbose(mut self, verbose:bool) -> Self {
		self.verbose = verbose;

		self
	}

	/// Set debug mode
	pub fn WithDebug(mut self, debug:bool) -> Self {
		self.debug = debug;

		self
	}
}

impl Default for BinaryConfig {

	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn test_binary_config_default() {
		let config = BinaryConfig::default();

		assert_eq!(config.name, "grove");

		assert!(!config.verbose);
	}

	#[test]
	fn test_binary_config_builder() {
		let config = BinaryConfig::default().WithVerbose(true).WithDebug(true);

		assert!(config.verbose);

		assert!(config.debug);
	}
}

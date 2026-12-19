//! # Binary::Build: runtime construction and service registration
//!
//! ## Contract
//!
//! - Declares the `RuntimeBuild` and `ServiceRegister` children.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own construction and
//!   registration behaviour.

pub mod RuntimeBuild;

pub mod ServiceRegister;

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn test_module_exists() {
		// Test that module can be imported
		let _ = RuntimeBuild::RuntimeBuild;

		let _ = ServiceRegister::ServiceRegister;
	}
}

//! Build Module (Binary)
//!
//! Provides runtime construction and service registration.
//! Used by the standalone Grove executable.
//!
//! Schema index: `Build` declares its child modules.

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

//! # Binary::Build: runtime construction and service registration
//!
//! ## What this is
//!
//! The module interface for the standalone Grove executable's build layer:
//! `RuntimeBuild` and `ServiceRegister` children plus a smoke test that both
//! modules exist.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   construction and registration behaviour.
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

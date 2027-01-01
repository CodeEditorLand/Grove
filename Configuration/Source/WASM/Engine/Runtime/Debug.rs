//! # WASM::Engine::Runtime::Debug: debug formatting
//!
//! ## Contract
//!
//! - `Debug` prints `WASMRuntime`.
//!
//! ## Limits
//!
//! - Prints the type name only.

impl std::fmt::Debug for EngineRuntime {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "WASMRuntime")
	}
}

use super::EngineRuntime;

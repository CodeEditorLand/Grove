//! # Host::Extension::ExtensionManager::Contract::ExtensionType: extension kind
//!
//! ## Contract
//!
//! - `Enum`: WASM, Native, JavaScript and Unknown extension kinds.
//!
//! ## Limits
//!
//! - Classification only; `DetermineExtensionType` owns the rule.

use serde::{Deserialize, Serialize};

/// Extension type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Enum {
	/// WebAssembly extension
	WASM,

	/// Native Rust extension
	Native,

	/// JavaScript/TypeScript extension (via Cocoon compatibility)
	JavaScript,

	/// Unknown type
	Unknown,
}

/// Extension state

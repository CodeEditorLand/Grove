//! # Host::Extension::ExtensionManager::Contract::ExtensionType: extension kind
//!
//! ## Contract
//!
//! - `ContractExtensionType`: WASM, Native, JavaScript and Unknown extension
//!   kinds.
//!
//! ## Limits
//!
//! - Classification only; `DetermineExtensionType` owns the rule.

/// Extension type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContractExtensionType {
	/// WebAssembly extension
	WASM,

	/// Native Rust extension
	Native,

	/// JavaScript/TypeScript extension (via Cocoon compatibility)
	JavaScript,

	/// Unknown type
	Unknown,
}

use serde::{Deserialize, Serialize};

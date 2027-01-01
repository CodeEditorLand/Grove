//! # WASM::Bridge::FunctionExport::Contract::ExportConfig: export policy
//!
//! ## Contract
//!
//! - `ExportConfiguration`: `auto_export`, `enable_stats`, `max_functions`,
//!   `name_prefix` and `guest_allocator`.
//! - `Default` enables export and stats, allows 1000 functions, prefixes
//!   `host_` and uses `__grove_alloc` for string returns.
//!
//! ## Limits
//!
//! - `guest_allocator: None` disables string returns (they trap when called).

pub mod Default;

/// Export configuration for WASM functions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportConfiguration {
	/// Enable function export by default
	pub auto_export: bool,

	/// Enable timing statistics
	pub enable_stats: bool,

	/// Maximum number of functions that can be exported
	pub max_functions: usize,

	/// Function name prefix for exports
	pub name_prefix: Option<String>,

	/// Guest allocator export used for string returns; `None` disables string
	/// returns (they trap when called).
	pub guest_allocator: Option<String>,
}

use serde::{Deserialize, Serialize};

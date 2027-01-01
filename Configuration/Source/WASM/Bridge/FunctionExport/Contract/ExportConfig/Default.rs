//! # WASM::Bridge::FunctionExport::Contract::ExportConfig::Default: default export policy
//!
//! ## Contract
//!
//! - `Default`: enables export and stats, allows 1000 functions, prefixes
//!   `host_` and uses `__grove_alloc` for string returns.
//!
//! ## Limits
//!
//! - Same defaults for every export manager.

impl Default for ExportConfiguration {
	fn default() -> Self {
		Self {
			auto_export: true,

			enable_stats: true,

			guest_allocator: Some("__grove_alloc".to_string()),

			max_functions: 1000,

			name_prefix: Some("host_".to_string()),
		}
	}
}

use super::ExportConfiguration;

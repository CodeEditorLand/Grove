//! # Transport::Channel::WASMTransport::Contract::WASMModuleInfo: loaded module metadata
//!
//! ## Contract
//!
//! - `ContractWASMModuleInfo`: module id, name, size, function count and load
//!   timestamp.
//!
//! ## Limits
//!
//! - Metadata only; carries no store or instance.

/// Information about a loaded WASM module
#[derive(Debug, Clone)]
pub struct ContractWASMModuleInfo {
	/// Module ID
	pub id: String,

	/// Module name (if available)
	pub name: Option<String>,

	/// Path to module file
	pub path: Option<PathBuf>,

	/// Module loaded timestamp
	pub loaded_at: u64,

	/// Function statistics
	pub function_stats: BBTreeMap<String, FunctionCallStats>,
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use crate::Transport::Channel::WASMTransport::Contract::FunctionCallStats::ContractFunctionCallStats as FunctionCallStats;

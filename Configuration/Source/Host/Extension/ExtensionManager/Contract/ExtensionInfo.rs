//! # Host::Extension::ExtensionManager::Contract::ExtensionInfo: extension record
//!
//! ## Contract
//!
//! - `ContractExtensionInfoRowType`: id, display name, description, version,
//!   publisher, path, entry point, type, state, activation events, capabilities
//!   and dependencies.
//!
//! ## Limits
//!
//! - Discovery snapshot only; not the live activation state.

/// Extension information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractExtensionInfoRowType {
	/// Extension ID (e.g., "publisher.extension-name")
	pub id: String,

	/// Extension display name
	pub display_name: String,

	/// Extension description
	pub description: String,

	/// Extension version
	pub version: String,

	/// Publisher name
	pub publisher: String,

	/// Path to extension directory
	pub path: PathBuf,

	/// Entry point file
	pub entry_point: PathBuf,

	/// Activation events
	pub activation_events: Vec<String>,

	/// Type of extension (wasm, native, etc.)
	pub extension_type: ExtensionType,

	/// Extension state
	pub state: ExtensionState,

	/// Extension capabilities
	pub capabilities: Vec<String>,

	/// Dependencies
	pub dependencies: Vec<String>,

	/// Extension manifest (JSON)
	pub manifest: serde_json::Value,

	/// Load timestamp
	pub loaded_at: u64,

	/// Activation timestamp
	pub activated_at: Option<u64>,
}

// Kind subject for one extension discovery record row.
Common::Define_Notice_Kind!(
	ExtensionInfoKind,
	"GroveExtensionInfo",
	ContractExtensionInfoRowType,
	Columns = [
		"id",
		"display_name",
		"description",
		"version",
		"publisher",
		"path",
		"entry_point",
		"activation_events",
		"extension_type",
		"state",
		"capabilities",
		"dependencies",
		"manifest",
		"loaded_at",
		"activated_at"
	]
);

/// Canonical Container row for one extension discovery record.
pub type ExtensionInfoRow = Common::Notice::Container<ExtensionInfoKind>;

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::Host::Extension::ExtensionManager::Contract::{
	ExtensionState::ContractExtensionState as ExtensionState,
	ExtensionType::ContractExtensionType as ExtensionType,
};

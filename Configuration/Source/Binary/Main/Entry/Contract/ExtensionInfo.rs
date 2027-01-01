//! # Binary::Main::Entry::Contract::ExtensionInfo: listed extension record
//!
//! ## Contract
//!
//! - `ContractExtensionInfoRow`: extension name, version, path and active flag.
//!
//! ## Limits
//!
//! - Discovery snapshot only; every entry is reported inactive.

/// Extension info for listing
#[derive(Debug, Clone)]
pub struct ContractExtensionInfoRow {
	/// Extension name
	pub name: String,

	/// Extension version
	pub version: String,

	/// Extension path
	pub path: PathBuf,

	/// Is active
	pub is_active: bool,
}

// Kind subject for one Grove binary extension listing row.
Common::Define_Notice_Kind!(
	BinaryExtensionInfoKind,
	"GroveBinaryExtensionInfo",
	ContractExtensionInfoRow,
	Columns = ["name", "version", "path", "is_active"]
);

/// Canonical Container row for one Grove binary extension listing.
pub type BinaryExtensionInfoRow =
	Common::Notice::Container<BinaryExtensionInfoKind>;

use std::path::PathBuf;

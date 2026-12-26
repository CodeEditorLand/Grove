//! # Binary::Main::Entry::Contract::ExtensionInfo: listed extension record
//!
//! ## Contract
//!
//! - `Struct`: extension name, version, path and active flag.
//!
//! ## Limits
//!
//! - Discovery snapshot only; every entry is reported inactive.

/// Extension info for listing
#[derive(Debug, Clone)]
pub struct Struct {

	/// Extension name
	pub name:String,

	/// Extension version
	pub version:String,

	/// Extension path
	pub path:PathBuf,

	/// Is active
	pub is_active:bool,
}

use std::path::PathBuf;

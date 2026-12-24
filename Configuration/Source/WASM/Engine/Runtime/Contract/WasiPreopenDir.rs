//! # WASM::Engine::Runtime::Contract::WasiPreopenDir: preopened WASI directory
//!
//! ## Contract
//!
//! - `Struct`: host directory path and guest-visible mount path.
//!
//! ## Limits
//!
//! - Describes the grant only; opening the directory happens when a store is
//!   built.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// One host directory granted to WASI guests.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// Host directory that is preopened.
	pub host_path:PathBuf,

	/// Guest-visible path the host directory is mounted at.
	pub guest_path:String,

	/// Whether the guest may write under the preopened directory.
	pub read_write:bool,
}

/// WASI preview1 capability grants for one runtime.
///
/// Every field is denied or empty by default: a guest gets no directories, no
/// environment, no arguments, no inherited stdio and no network unless the
/// host grants it here.

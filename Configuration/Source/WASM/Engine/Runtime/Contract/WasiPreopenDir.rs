//! # WASM::Engine::Runtime::Contract::WasiPreopenDir: preopened WASI directory
//!
//! ## Contract
//!
//! - `WasiPreopenDirectory`: host directory path and guest-visible mount path.
//!
//! ## Limits
//!
//! - Describes the grant only; opening the directory happens when a store is
//!   built.

/// One host directory granted to WASI guests.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WasiPreopenDirectory {
	/// Host directory that is preopened.
	pub host_path: PathBuf,

	/// Guest-visible path the host directory is mounted at.
	pub guest_path: String,

	/// Whether the guest may write under the preopened directory.
	pub read_write: bool,
}

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

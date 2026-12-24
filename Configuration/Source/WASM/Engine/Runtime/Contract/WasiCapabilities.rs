//! # WASM::Engine::Runtime::Contract::WasiCapabilities: WASI capability grants
//!
//! ## Contract
//!
//! - `Struct`: deny-by-default WASI preview1 grants: preopened directories,
//!   environment variables, arguments, stdio inheritance, host env/args
//!   inheritance and network access.
//!
//! ## Limits
//!
//! - Grants only; enforcement lives in the store and linker.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::WASM::Engine::Runtime::Contract::WasiPreopenDir::Struct as WasiPreopenDir;

/// WASI preview1 capability grants for one runtime.
///
/// Every field is denied or empty by default: a guest gets no directories, no
/// environment, no arguments, no inherited stdio and no network unless the
/// host grants it here.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// Host directories mounted into the guest filesystem.
	pub preopened_dirs:Vec<WasiPreopenDir>,

	/// Environment variables granted to the guest.
	pub env:Vec<(String, String)>,

	/// Arguments granted to the guest.
	pub args:Vec<String>,

	/// Inherit the host process environment.
	pub inherit_env:bool,

	/// Inherit the host process arguments.
	pub inherit_args:bool,

	/// Inherit host stdin/stdout/stderr.
	pub inherit_stdio:bool,

	/// Allow WASI sockets (TCP, UDP and IP name lookup).
	pub allow_network:bool,
}

/// Configuration for the WASM runtime
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]

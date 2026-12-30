//! # Binary::Main::Entry::Contract::BuildResult: build outcome
//!
//! ## Contract
//!
//! - `Struct`: success flag, output path and compile time in milliseconds.
//! - `Success::success(&self) -> bool`: returns the success flag.
//!
//! ## Limits
//!
//! - Result only; `BuildWASMModule` owns the build.

pub mod Success;

/// Build result
#[derive(Debug, Clone)]
pub struct Struct {

	/// Whether build succeeded
	pub success:bool,

	/// Output path
	pub output_path:PathBuf,

	/// Compile time in ms
	pub compile_time_ms:u64,
}

use std::path::PathBuf;

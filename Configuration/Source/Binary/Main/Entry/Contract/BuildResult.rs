//! # Binary::Main::Entry::Contract::BuildResult: build outcome
//!
//! ## Contract
//!
//! - `ContractBuildResult`: success flag, output path and compile time in
//!   milliseconds.
//! - `Success::success(&self) -> bool`: returns the success flag.
//!
//! ## Limits
//!
//! - Result only; `BuildWASMModule` owns the build.

pub mod Success;

/// Build result
#[derive(Debug, Clone)]
pub struct ContractBuildResult {
	/// Whether build succeeded
	pub success: bool,

	/// Output path
	pub output_path: PathBuf,

	/// Compile time in ms
	pub compile_time_ms: u64,
}

// Kind subject for one Grove WASM build result row.
Common::Define_Notice_Kind!(
	BuildResultKind,
	"GroveBuildResult",
	ContractBuildResult,
	Columns = ["success", "output_path", "compile_time_ms"]
);

/// Canonical Container row for one Grove WASM build result.
pub type BuildResultRow = Common::Notice::Container<BuildResultKind>;

use std::path::PathBuf;

//! # Main::CliArgs: the binary's command-line arguments
//!
//! ## What this is
//!
//! Everything the standalone Grove binary takes from its command line - mode,
//! extension path, transport, the gRPC and Mountain addresses, WASI, memory and
//! execution limits, and verbosity - with a `Default` that describes a local
//! standalone run.
//!
//! ## What it refuses
//!
//! - A limit that is not stated: the memory ceiling and execution timeout are
//!   fields with explicit defaults, so the binary never runs unbounded by
//!   omission.

/// CLI arguments wrapper
#[derive(Debug, Clone)]
pub struct CliArgs {
	/// Mode of operation
	pub mode:String,

	/// Extension path
	pub extension:Option<String>,

	/// Transport type
	pub transport:String,

	/// gRPC address
	pub grpc_address:String,

	/// Mountain address (for service mode)
	pub mountain_address:String,

	/// Enable WASI
	pub wasi:bool,

	/// Memory limit in MB
	pub memory_limit_mb:u64,

	/// Max execution time in ms
	pub max_execution_time_ms:u64,

	/// Enable verbose logging
	pub verbose:bool,
}

impl Default for CliArgs {
	fn default() -> Self {
		Self {
			mode:"standalone".to_string(),

			extension:None,

			transport:"wasm".to_string(),

			grpc_address:"127.0.0.1:50051".to_string(),

			mountain_address:"127.0.0.1:50050".to_string(),

			wasi:true,

			memory_limit_mb:512,

			max_execution_time_ms:30000,

			verbose:false,
		}
	}
}

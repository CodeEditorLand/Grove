//! # Binary::Main::CLIArgs: the binary's command-line arguments
//!
//! ## Contract
//!
//! - `CLIArgs`: carries `mode`, optional `extension`, `transport`,
//!   `grpc_address`, `mountain_address`, `wasi`, `memory_limit_mb`,
//!   `max_execution_time_ms` and `verbose`.
//! - `Default`: sets `mode` to `standalone`, `transport` to `wasm`, addresses
//!   to `127.0.0.1:50051` and `127.0.0.1:50050`, `wasi` true, memory 512 MB,
//!   execution 30000 ms, `verbose` false and `extension` `None`.
//!
//! ## Limits
//!
//! - Does not parse command-line arguments; it is a plain data record with
//!   defaults.

/// Command-line arguments for the standalone Grove binary.
#[derive(Debug, Clone)]
pub struct CLIArgs {

	/// Mode of operation
	pub mode:String,

	/// Extension path
	pub Extension:Option<String>,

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

impl Default for CLIArgs {

	fn default() -> Self {
		Self {
			Extension:None,

			grpc_address:"127.0.0.1:50051".to_string(),

			max_execution_time_ms:30000,

			memory_limit_mb:512,

			mode:"standalone".to_string(),

			mountain_address:"127.0.0.1:50050".to_string(),

			transport:"wasm".to_string(),

			verbose:false,

			wasi:true,
		}
	}
}

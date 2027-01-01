//! # Binary::Main::CLIArgs: the binary's command-line arguments
//!
//! ## Contract
//!
//! - `CLIArgument`: carries `mode`, optional `extension`, `transport`,
//!   `grpc_address`, `mountain_address`, `wasi`, `memory_limit_mb`,
//!   `max_execution_time_ms` and `verbose`.
//! - `Default`: sets `mode` to `standalone`, `transport` to `wasm`, addresses
//!   to `127.0.0.1:50051` and `ws://127.0.0.1:5051`, `wasi` true, memory 512
//!   MB, execution 30000 ms, `verbose` false and `extension` `None`.
//!
//! ## Limits
//!
//! - Does not parse command-line arguments; it is a plain data record with
//!   defaults.

pub mod Default;

/// Command-line arguments for the standalone Grove binary.
#[derive(Debug, Clone)]
pub struct CLIArgument {
	/// Mode of operation
	pub mode: String,

	/// Extension path
	pub Extension: Option<String>,

	/// Transport type
	pub transport: String,

	/// gRPC address
	pub grpc_address: String,

	/// Mountain address (for service mode)
	pub mountain_address: String,

	/// Enable WASI
	pub wasi: bool,

	/// Memory limit in MB
	pub memory_limit_mb: u64,

	/// Max execution time in ms
	pub max_execution_time_ms: u64,

	/// Enable verbose logging
	pub verbose: bool,
}

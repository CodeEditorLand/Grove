//! # Binary::Main::CLIArgs::Default: the default arguments
//!
//! ## Contract
//!
//! - `Default::default() -> Struct`: sets `mode` to `standalone`, `transport`
//!   to `wasm`, addresses to `127.0.0.1:50051` and `ws://127.0.0.1:5051`,
//!   `wasi` true, memory 512 MB, execution 30000 ms, `verbose` false and
//!   `extension` `None`.
//!
//! ## Limits
//!
//! - Does not read the process arguments.

impl Default for CLIArgument {
	fn default() -> Self {
		Self {
			Extension: None,

			grpc_address:
				Common::Generated::Endpoint::MountaingRPC_DefaultAddress
					.to_string(),

			max_execution_time_ms: 30000,

			memory_limit_mb: 512,

			mode: "standalone".to_string(),

			mountain_address: format!(
				"ws://{}",
				Common::Generated::Endpoint::MountainDebugREPL_DefaultAddress
			),

			transport: "wasm".to_string(),

			verbose: false,

			wasi: true,
		}
	}
}

use super::CLIArgument;

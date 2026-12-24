//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `Enum`: the closed set of Grove verbs, one variant per command spelling
//!   (`Standalone`, `Service`, `Validate`, `Build`, `List`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every long flag with `#[arg(long = "...")]` (mechanism: explicit
//!   attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn::Fn` (mechanism: `match`
//!   without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn::Fn` matches this enum
//!   and the `CLI::Run` helpers own the work.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

use std::path::PathBuf;

use clap::Subcommand;

pub mod Common;

/// The Grove verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum Enum {
	/// Run Grove in standalone mode
	#[command(name = "Standalone")]
	Standalone {
		/// Verbosity and log format
		#[command(flatten)]
		Common:Common::Struct,

		/// Path to extension directory or manifest
		#[arg(long = "Extension", short = 'e')]
		Extension:Option<PathBuf>,

		/// Transport type (grpc, ipc, wasm); any other value uses the default
		#[arg(long = "Transport", short = 't', default_value = "wcs")]
		Transport:String,

		/// Listen address for the gRPC server
		#[arg(long = "GrpcAddress", default_value = "127.0.0.1:50051")]
		gRPCAddress:String,

		/// Enable WASM WASI support
		#[arg(long = "Wasi")]
		Wasi:bool,

		/// Memory limit in MB for WASM modules
		#[arg(long = "MemoryLimitMb", default_value_t = 512)]
		MemoryLimitMb:u64,

		/// Maximum execution time in milliseconds
		#[arg(long = "MaxExecutionTimeMs", default_value_t = 30000)]
		MaxExecutionTimeMs:u64,

		/// Grant a read-only host directory to WASI guests (`HOST` or
		/// `HOST=GUEST`)
		#[arg(long = "PreopenedDir")]
		PreopenedDir:Vec<String>,

		/// Grant a read-write host directory to WASI guests (`HOST` or
		/// `HOST=GUEST`)
		#[arg(long = "PreopenedDirRw")]
		PreopenedDirRw:Vec<String>,

		/// Grant one environment variable to WASI guests (`KEY=VALUE`)
		#[arg(long = "WasiEnv")]
		WasiEnv:Vec<String>,

		/// Allow WASI guests TCP/UDP/name-lookup access
		#[arg(long = "AllowNetwork")]
		AllowNetwork:bool,

		/// Directory for wasmtime's compilation cache
		#[arg(long = "CacheDir")]
		CacheDir:Option<PathBuf>,

		/// Enable wasmtime's compilation cache
		#[arg(long = "EnableCache")]
		EnableCache:bool,
	},

	/// Run Grove as a service connected to Mountain
	#[command(name = "Service")]
	Service {
		/// Verbosity and log format
		#[command(flatten)]
		Common:Common::Struct,

		/// Mountain gRPC address
		#[arg(
			long = "MountainAddress",
			short = 'm',
			default_value = "127.0.0.1:50050"
		)]
		MountainAddress:String,

		/// Service name identification
		#[arg(long = "ServiceName")]
		ServiceName:Option<String>,

		/// Enable auto-reconnect
		#[arg(long = "AutoReconnect")]
		AutoReconnect:bool,
	},

	/// Load and validate an extension without activating
	#[command(name = "Validate")]
	Validate {
		/// Verbosity and log format
		#[command(flatten)]
		Common:Common::Struct,

		/// Path to the extension manifest
		#[arg(long = "ManifestPath")]
		ManifestPath:PathBuf,

		/// Detailed validation output
		#[arg(long = "Detailed", short = 'd')]
		Detailed:bool,
	},

	/// Build a WASM module from Rust source
	#[command(name = "Build")]
	Build {
		/// Verbosity and log format
		#[command(flatten)]
		Common:Common::Struct,

		/// Source directory
		#[arg(long = "Source", short = 's')]
		Source:PathBuf,

		/// Output path for the WASM module
		#[arg(long = "Output", short = 'o')]
		Output:PathBuf,

		/// Optimization level (0-3, s, z)
		#[arg(long = "OptLevel", default_value = "3")]
		OptLevel:String,

		/// Target triple (e.g., wasm32-wasi)
		#[arg(long = "Target")]
		Target:Option<String>,
	},

	/// List all loaded extensions
	#[command(name = "List")]
	List {
		/// Verbosity and log format
		#[command(flatten)]
		Common:Common::Struct,

		/// Show detailed information
		#[arg(long = "Detailed", short = 'd')]
		Detailed:bool,
	},
}

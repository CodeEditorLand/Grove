//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `CLIVerbEnum`: the closed set of Grove verbs, one variant per command
//!   spelling (`Standalone`, `Service`, `Host`, `Validate`, `Build`, `List`).
//!   `Host` exists only with the `grpc` and `wasm` features on non-wasm32
//!   targets.
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every long flag with `#[arg(long = "...")]` (mechanism: explicit
//!   attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn::Fn` (mechanism:
//!   `match` without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn::Fn` matches this
//!   enum and the `CLI::Run` helpers own the work.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

pub mod Common;

/// The Grove verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum CLIVerbEnum {
	/// Run Grove in standalone mode
	#[command(name = "Standalone")]
	Standalone {
		/// Verbosity and log format
		#[command(flatten)]
		Common: Common::VerbCommon,

		/// Path to extension directory or manifest
		#[arg(long = "Extension", short = 'e', alias = "extension")]
		Extension: Option<PathBuf>,

		/// Transport type (grpc, ipc, wasm); any other value uses the default
		#[arg(
			long = "Transport",
			short = 't',
			default_value = "wcs",
			alias = "transport"
		)]
		Transport: String,

		/// Listen address for the gRPC server
		#[arg(long = "gRPCAddress", default_value = GeneratedEndpoint::MountaingRPC_DefaultAddress, aliases = ["grpcaddress", "grpc-address"])]
		gRPCAddress: String,

		/// Enable WASM WASI support
		#[arg(long = "Wasi", alias = "wasi")]
		Wasi: bool,

		/// Memory limit in MB for WASM modules
		#[arg(long = "MemoryLimitMb", default_value_t = 512, aliases = ["memorylimitmb", "memory-limit-mb"])]
		MemoryLimitMb: u64,

		/// Maximum execution time in milliseconds
		#[arg(long = "MaxExecutionTimeMs", default_value_t = 30000, aliases = ["maxexecutiontimems", "max-execution-time-ms"])]
		MaxExecutionTimeMs: u64,

		/// Grant a read-only host directory to WASI guests (`HOST` or
		/// `HOST=GUEST`)
		#[arg(long = "PreopenedDir", aliases = ["preopeneddir", "preopened-dir"])]
		PreopenedDir: Vec<String>,

		/// Grant a read-write host directory to WASI guests (`HOST` or
		/// `HOST=GUEST`)
		#[arg(long = "PreopenedDirRw", aliases = ["preopeneddirrw", "preopened-dir-rw"])]
		PreopenedDirRw: Vec<String>,

		/// Grant one environment variable to WASI guests (`KEY=VALUE`)
		#[arg(long = "WasiEnv", aliases = ["wasienv", "wasi-env"])]
		WasiEnv: Vec<String>,

		/// Allow WASI guests TCP/UDP/name-lookup access
		#[arg(long = "AllowNetwork", aliases = ["allownetwork", "allow-network"])]
		AllowNetwork: bool,

		/// Directory for wasmtime's compilation cache
		#[arg(long = "CacheDir", aliases = ["cachedir", "cache-dir"])]
		CacheDir: Option<PathBuf>,

		/// Enable wasmtime's compilation cache
		#[arg(long = "EnableCache", aliases = ["enablecache", "enable-cache"])]
		EnableCache: bool,
	},

	/// Run Grove as a gRPC host server exposing GroveService and
	/// GroveEventStream
	#[cfg(all(
		feature = "grpc",
		feature = "wasm",
		not(target_arch = "wasm32")
	))]
	#[command(name = "Host")]
	Host {
		/// Verbosity and log format
		#[command(flatten)]
		Common: Common::VerbCommon,

		/// Path to extension directory or manifest to load and activate at
		/// startup
		#[arg(long = "Extension", short = 'e', alias = "extension")]
		Extension: Option<PathBuf>,

		/// Address to listen on for GroveService gRPC clients
		#[arg(long = "ListenAddress", default_value = GeneratedEndpoint::MountaingRPC_DefaultAddress, aliases = ["listenaddress", "listen-address"])]
		ListenAddress: String,

		/// Transport type for the API peer (grpc, ipc, wasm); any other value
		/// is refused
		#[arg(
			long = "Transport",
			short = 't',
			default_value = "wcs",
			alias = "transport"
		)]
		Transport: String,

		/// Peer address for the outbound gRPC transport
		#[arg(long = "gRPCAddress", default_value = GeneratedEndpoint::GrovegRPC_DefaultAddress, aliases = ["grpcaddress", "grpc-address"])]
		gRPCAddress: String,

		/// Enable WASM WASI support
		#[arg(long = "Wasi", alias = "wasi")]
		Wasi: bool,

		/// Memory limit in MB for WASM modules
		#[arg(long = "MemoryLimitMb", default_value_t = 512, aliases = ["memorylimitmb", "memory-limit-mb"])]
		MemoryLimitMb: u64,

		/// Maximum execution time in milliseconds
		#[arg(long = "MaxExecutionTimeMs", default_value_t = 30000, aliases = ["maxexecutiontimems", "max-execution-time-ms"])]
		MaxExecutionTimeMs: u64,

		/// Grant a read-only host directory to WASI guests (`HOST` or
		/// `HOST=GUEST`)
		#[arg(long = "PreopenedDir", aliases = ["preopeneddir", "preopened-dir"])]
		PreopenedDir: Vec<String>,

		/// Grant a read-write host directory to WASI guests (`HOST` or
		/// `HOST=GUEST`)
		#[arg(long = "PreopenedDirRw", aliases = ["preopeneddirrw", "preopened-dir-rw"])]
		PreopenedDirRw: Vec<String>,

		/// Grant one environment variable to WASI guests (`KEY=VALUE`)
		#[arg(long = "WasiEnv", aliases = ["wasienv", "wasi-env"])]
		WasiEnv: Vec<String>,

		/// Allow WASI guests TCP/UDP/name-lookup access
		#[arg(long = "AllowNetwork", aliases = ["allownetwork", "allow-network"])]
		AllowNetwork: bool,

		/// Directory for wasmtime's compilation cache
		#[arg(long = "CacheDir", aliases = ["cachedir", "cache-dir"])]
		CacheDir: Option<PathBuf>,

		/// Enable wasmtime's compilation cache
		#[arg(long = "EnableCache", aliases = ["enablecache", "enable-cache"])]
		EnableCache: bool,
	},

	/// Run Grove as a service connected to Mountain
	#[command(name = "Service")]
	Service {
		/// Verbosity and log format
		#[command(flatten)]
		Common: Common::VerbCommon,

		/// Mountain Mist WebSocket address
		#[arg(
			long = "MountainAddress",
			short = 'm',
			default_value_t = ResolveDefaultMountainAddress(),
			aliases = ["mountainaddress", "mountain-address"]
		)]
		MountainAddress: String,

		/// Service name identification
		#[arg(long = "ServiceName", aliases = ["servicename", "service-name"])]
		ServiceName: Option<String>,

		/// Enable auto-reconnect
		#[arg(long = "AutoReconnect", aliases = ["autoreconnect", "auto-reconnect"])]
		AutoReconnect: bool,
	},

	/// Load and validate an extension without activating
	#[command(name = "Validate")]
	Validate {
		/// Verbosity and log format
		#[command(flatten)]
		Common: Common::VerbCommon,

		/// Path to the extension manifest
		#[arg(long = "ManifestPath", aliases = ["manifestpath", "manifest-path"])]
		ManifestPath: PathBuf,

		/// Detailed validation output
		#[arg(long = "Detailed", short = 'd', alias = "detailed")]
		Detailed: bool,
	},

	/// Build a WASM module from Rust source
	#[command(name = "Build")]
	Build {
		/// Verbosity and log format
		#[command(flatten)]
		Common: Common::VerbCommon,

		/// Source directory
		#[arg(long = "Source", short = 's', alias = "source")]
		Source: PathBuf,

		/// Output path for the WASM module
		#[arg(long = "Output", short = 'o', alias = "output")]
		Output: PathBuf,

		/// Optimization level (0-3, s, z)
		#[arg(long = "OptLevel", default_value = "3", aliases = ["optlevel", "opt-level"])]
		OptLevel: String,

		/// Target triple (e.g., wasm32-wasi)
		#[arg(long = "Target", alias = "target")]
		Target: Option<String>,
	},

	/// List all loaded extensions
	#[command(name = "List")]
	List {
		/// Verbosity and log format
		#[command(flatten)]
		Common: Common::VerbCommon,

		/// Show detailed information
		#[arg(long = "Detailed", short = 'd', alias = "detailed")]
		Detailed: bool,
	},
}

/// The default Mountain Mist WebSocket address, built from the generated
/// `MountainDebugREPL_DefaultAddress` endpoint row.
fn ResolveDefaultMountainAddress() -> String {
	format!("ws://{}", GeneratedEndpoint::MountainDebugREPL_DefaultAddress)
}

use std::path::PathBuf;

use ::Common::Generated::Endpoint as GeneratedEndpoint;
use clap::Subcommand;

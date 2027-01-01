//! # Transport::Factory::CreateWASMTransport: build a WASM transport
//!
//! ## Contract
//!
//! - `Fn(EnableWASI: bool, MemoryLimitMegabytes: u64,
//!   MaxExecutionTimeMilliseconds: u64) -> Result<Strategy::Transport>`: async;
//!   builds a WASM transport on the ambient reactor.
//! - Refuses a WASM construction the child constructor rejects (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Async because the WASM runtime is built on the ambient reactor, so the
//!   epoch ticker outlives the constructor.
//! - Without the `wasm` feature the function does not exist.

/// Creates a WASM transport with the given configuration.
///
/// Async because the WASM runtime is built on the ambient reactor, so the
/// epoch ticker outlives the constructor.
///
/// # Errors
///
/// Returns an error when the WASM runtime cannot be created.
#[cfg(feature = "wasm")]
pub async fn Fn(
	EnableWASI:bool,

	MemoryLimitMegabytes:u64,

	MaxExecutionTimeMilliseconds:u64,
) -> Result<Transport> {

	Ok(Transport::WASM(
		WASMTransport::ChannelWASMTransport::new(
			EnableWASI,

			MemoryLimitMegabytes,

			MaxExecutionTimeMilliseconds,
		)
		.await?,
	))
}

use anyhow::Result;

use crate::Transport::Strategy::Transport::StrategyTransport as Transport;

#[cfg(feature = "wasm")]
use crate::Transport::Channel::WASMTransport;

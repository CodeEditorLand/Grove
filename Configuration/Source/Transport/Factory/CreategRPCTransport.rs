//! # Transport::Factory::CreategRPCTransport: build a gRPC transport
//!
//! ## Contract
//!
//! - `Fn(Address: &str) -> Result<Strategy::Transport>`: builds a gRPC
//!   transport for `Address`.
//! - Refuses a gRPC construction the child constructor rejects (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Without the `grpc` feature the call returns an error.

/// Creates a gRPC transport connecting to the given address.
///
/// # Errors
///
/// Propagates any error from `gRPCTransport::ChannelgRPCTransport::New`; that
/// constructor currently never fails.
pub fn Fn(Address: &str) -> Result<Transport> {
	#[cfg(feature = "grpc")]
	{
		return Ok(Transport::gRPC(gRPCTransport::ChannelgRPCTransport::New(
			Address,
		)?));

		use crate::Transport::Channel::gRPCTransport;
	}

	#[cfg(not(feature = "grpc"))]
	{
		let _ = Address;

		Err(anyhow::anyhow!("gRPC feature disabled"))
	}
}

use anyhow::Result;

use crate::Transport::Strategy::Transport::StrategyTransport as Transport;

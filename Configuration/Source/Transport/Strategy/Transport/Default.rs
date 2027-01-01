//! # Transport::Strategy::Transport::Default: default transport selection
//!
//! ## Contract
//!
//! - `Default`: builds a gRPC transport at `127.0.0.1:50050` (falling back to
//!   `0.0.0.0:50050`) when the `grpc` feature is enabled; otherwise builds the
//!   platform IPC transport.
//!
//! ## Limits
//!
//! - Panics if both gRPC constructors fail or, without `grpc`, if the platform
//!   has no IPC transport (mechanism: `expect`).

impl Default for StrategyTransport {

	fn default() -> Self {
		#[cfg(feature = "grpc")]
		{
			return Self::gRPC(
				gRPCTransport::ChannelgRPCTransport::New(
					Common::Generated::Endpoint::GrovegRPC_DefaultAddress,
				)
				.unwrap_or_else(|_| {
					gRPCTransport::ChannelgRPCTransport::New(&format!(
						"0.0.0.0:{}",

						Common::Generated::Endpoint::GrovegRPC_DefaultPort
					))
					.expect("Failed to create default gRPC transport")
				}),
			);
		}

		#[cfg(not(feature = "grpc"))]
		{
			Self::IPC(
				IPCTransport::New()
					.expect("Failed to create default IPC transport"),
			)
		}
	}
}

use super::StrategyTransport;

use crate::Transport::Channel::IPCTransport::ChannelIPCTransport as IPCTransport;

#[cfg(feature = "grpc")]
use crate::Transport::Channel::gRPCTransport;

#[cfg(feature = "wasm")]
use crate::Transport::Channel::WASMTransport::ChannelWASMTransport as WASMTransportImpl;

#[cfg(feature = "websocket")]
use crate::Transport::Channel::MistTransport::websocket::MistTransport;

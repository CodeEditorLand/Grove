//! # Transport::Strategy::Transport::Accessors::AsgRPC: gRPC variant accessor
//!
//! ## Contract
//!
//! - `Enum::AsgRPC(&self) -> Option<&gRPCTransport::ChannelgRPCTransport>`: returns the gRPC
//!   transport when this is the gRPC variant.
//!
//! ## Limits
//!
//! - Gated on the `grpc` feature.

impl StrategyTransport {

	/// Get gRPC transport reference (if applicable)
	#[cfg(feature = "grpc")]
	pub fn AsgRPC(&self) -> Option<&gRPCTransport::ChannelgRPCTransport> {
		match self {
			Self::gRPC(Transport) => Some(Transport),

			_ => None,
		}
	}
}

use crate::Transport::{
	Channel::IPCTransport::ChannelIPCTransport as IPCTransport,
	Strategy::Transport::StrategyTransport,
};

#[cfg(feature = "grpc")]
use crate::Transport::Channel::gRPCTransport;

#[cfg(feature = "wasm")]
use crate::Transport::Channel::WASMTransport::ChannelWASMTransport as WASMTransportImpl;

#[cfg(feature = "websocket")]
use crate::Transport::Channel::MistTransport::websocket::MistTransport;

//! # Transport::Strategy::Transport::Lifecycle::IsConnected: connection predicate
//!
//! ## Contract
//!
//! - `Enum::IsConnected(&self) -> bool`: delegates to the wrapped transport.
//!
//! ## Limits
//!
//! - Predicate only.

impl StrategyTransport {

	/// Check if the transport is connected
	pub fn IsConnected(&self) -> bool {
		match self {
			#[cfg(feature = "grpc")]
			Self::gRPC(transport) => transport.IsConnected(),

			Self::IPC(transport) => transport.IsConnected(),

			#[cfg(feature = "wasm")]
			Self::WASM(transport) => transport.IsConnected(),

			#[cfg(feature = "websocket")]
			Self::WebSocket(transport) => transport.IsConnected(),
		}
	}
}

use crate::Transport::{
	Channel::IPCTransport::ChannelIPCTransport as IPCTransport,
	Strategy::{
		Transport::StrategyTransport,
		TransportStrategy::StrategyTransportStrategy as TransportStrategy,
	},
};

#[cfg(feature = "grpc")]
use crate::Transport::Channel::gRPCTransport;

#[cfg(feature = "wasm")]
use crate::Transport::Channel::WASMTransport::ChannelWASMTransport as WASMTransportImpl;

#[cfg(feature = "websocket")]
use crate::Transport::Channel::MistTransport::websocket::MistTransport;

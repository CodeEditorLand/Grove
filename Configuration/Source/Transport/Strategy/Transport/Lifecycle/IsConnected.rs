//! # Transport::Strategy::Transport::Lifecycle::IsConnected: connection predicate
//!
//! ## Contract
//!
//! - `Enum::IsConnected(&self) -> bool`: delegates to the wrapped transport.
//!
//! ## Limits
//!
//! - Predicate only.

use crate::Transport::Strategy::Transport::Enum;
use crate::Transport::Strategy::TransportStrategy::Trait as TransportStrategy;

use crate::Transport::Channel::IPCTransport::Struct as IPCTransport;
#[cfg(feature = "grpc")]
use crate::Transport::Channel::GRPCTransport;
#[cfg(feature = "wasm")]
use crate::Transport::Channel::WASMTransport::Struct as WASMTransportImpl;
#[cfg(feature = "websocket")]
use crate::Transport::Channel::MistTransport::websocket::MistTransport;

impl Enum {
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

//! # Transport::Strategy::Transport::Accessors::AsWASM: WASM variant accessor
//!
//! ## Contract
//!
//! - `Enum::AsWASM(&self) -> Option<&WASMTransportImpl>`: returns the WASM
//!   transport when this is the WASM variant.
//!
//! ## Limits
//!
//! - Gated on the `wasm` feature.

impl StrategyTransport {

	/// Get WASM transport reference (if applicable)
	#[cfg(feature = "wasm")]
	pub fn AsWASM(&self) -> Option<&WASMTransportImpl> {
		match self {
			Self::WASM(transport) => Some(transport),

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

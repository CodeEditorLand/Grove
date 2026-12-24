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

impl Enum {
	/// Get WASM transport reference (if applicable)
	#[cfg(feature = "wasm")]
	pub fn AsWASM(&self) -> Option<&WASMTransportImpl> {
		match self {
			Self::WASM(transport) => Some(transport),

			_ => None,
		}
	}
}

use crate::Transport::Strategy::Transport::Enum;

use crate::Transport::Channel::IPCTransport::Struct as IPCTransport;
#[cfg(feature = "grpc")]
use crate::Transport::Channel::GRPCTransport;
#[cfg(feature = "wasm")]
use crate::Transport::Channel::WASMTransport::Struct as WASMTransportImpl;
#[cfg(feature = "websocket")]
use crate::Transport::Channel::MistTransport::websocket::MistTransport;

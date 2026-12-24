//! # Transport::Strategy::Transport::Accessors::AsgRPC: gRPC variant accessor
//!
//! ## Contract
//!
//! - `Enum::AsgRPC(&self) -> Option<&GRPCTransport::Struct>`: returns the gRPC
//!   transport when this is the gRPC variant.
//!
//! ## Limits
//!
//! - Gated on the `grpc` feature.

use crate::Transport::Strategy::Transport::Enum;

use crate::Transport::Channel::IPCTransport::Struct as IPCTransport;
#[cfg(feature = "grpc")]
use crate::Transport::Channel::GRPCTransport;
#[cfg(feature = "wasm")]
use crate::Transport::Channel::WASMTransport::Struct as WASMTransportImpl;
#[cfg(feature = "websocket")]
use crate::Transport::Channel::MistTransport::websocket::MistTransport;

impl Enum {
	/// Get gRPC transport reference (if applicable)
	#[cfg(feature = "grpc")]
	pub fn AsgRPC(&self) -> Option<&GRPCTransport::Struct> {
		match self {
			Self::gRPC(Transport) => Some(Transport),

			_ => None,
		}
	}
}

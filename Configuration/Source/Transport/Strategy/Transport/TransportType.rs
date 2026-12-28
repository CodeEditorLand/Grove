//! # Transport::Strategy::Transport::TransportType: transport kind accessor
//!
//! ## Contract
//!
//! - `Enum::TransportType(&self) -> TransportType`: returns the kind of the
//!   wrapped transport.
//!
//! ## Limits
//!
//! - Kind only; does not connect.

impl Enum {

	/// Get the transport type
	pub fn TransportType(&self) -> TransportType {
		match self {
			#[cfg(feature = "grpc")]
			Self::gRPC(_) => TransportType::gRPC,

			Self::IPC(_) => TransportType::IPC,

			#[cfg(feature = "wasm")]
			Self::WASM(_) => TransportType::WASM,

			#[cfg(feature = "websocket")]
			Self::WebSocket(_) => TransportType::WebSocket,
		}
	}
}

use super::Enum;

use crate::Transport::Strategy::TransportType::Enum as TransportType;

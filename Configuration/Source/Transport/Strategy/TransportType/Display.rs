//! # Transport::Strategy::TransportType::Display: display formatting
//!
//! ## Contract
//!
//! - `Display` prints `grpc`, `ipc`, `wasm`, `websocket` or `unknown`.
//!
//! ## Limits
//!
//! - Lowercase names only.

impl fmt::Display for StrategyTransportType {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::gRPC => write!(f, "grpc"),

			Self::IPC => write!(f, "ipc"),

			Self::WASM => write!(f, "wasm"),

			Self::WebSocket => write!(f, "websocket"),

			Self::Unknown => write!(f, "unknown"),
		}
	}
}

use std::fmt;

use super::StrategyTransportType;

//! # Transport::Strategy::TransportType::FromStr: transport kind parsing
//!
//! ## Contract
//!
//! - `FromStr` accepts `grpc`, `ipc`, `wasm`, `websocket` and `ws`; anything
//!   else is refused with `Unknown transport type: <value>`.
//!
//! ## Limits
//!
//! - Case-insensitive matching; no other aliases.

impl std::str::FromStr for StrategyTransportType {

	type Err = anyhow::Error;

	fn from_str(s:&str) -> Result<Self, Self::Err> {
		match s.to_lowercase().as_str() {
			"grpc" => Ok(Self::gRPC),

			"ipc" => Ok(Self::IPC),

			"wasm" => Ok(Self::WASM),

			"websocket" | "ws" => Ok(Self::WebSocket),

			_ => Err(anyhow::anyhow!("Unknown transport type: {}", s)),
		}
	}
}

use super::StrategyTransportType;

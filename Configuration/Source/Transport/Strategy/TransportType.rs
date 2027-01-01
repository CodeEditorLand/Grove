//! # Transport::Strategy::TransportType: transport kind enumeration
//!
//! ## Contract
//!
//! - `StrategyTransportType`: the `gRPC`, `IPC`, `WASM`, `WebSocket` and
//!   `Unknown` variants.
//! - `Display` prints `grpc`, `ipc`, `wasm`, `websocket` or `unknown`;
//!   `FromStr` accepts `grpc`, `ipc`, `wasm`, `websocket` and `ws` and refuses
//!   anything else (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Wire names are lowercase only.

pub mod Display;

pub mod FromStr;

/// Transport type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StrategyTransportType {
	/// gRPC transport
	gRPC,

	/// Inter-process communication
	IPC,

	/// Direct WASM module communication
	WASM,

	/// Local JSON-RPC WebSocket (Mist transport)
	WebSocket,

	/// Unknown/unspecified transport
	Unknown,
}

use serde::{Deserialize, Serialize};

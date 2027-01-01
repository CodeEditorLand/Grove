//! # Transport::Strategy::Transport: the transport union
//!
//! ## Contract
//!
//! - `StrategyTransport`: wraps the four strategy implementations (gRPC, IPC, WASM,
//!   WebSocket), each gated by its feature.
//! - `TransportType`, `connect`, `send`, `SendNoResponse`, `close` and
//!   `IsConnected` delegate to the wrapped transport; the `As*` accessors
//!   return the matching variant or `None`.
//! - `Default` builds a gRPC transport at `127.0.0.1:50050` (falling back to
//!   `0.0.0.0:50050`) when the `grpc` feature is enabled; without that feature
//!   it builds the platform IPC transport.
//!
//! ## Limits
//!
//! - Does not expose an accessor for the WebSocket variant.

pub mod Accessors;

pub mod Default;

pub mod Display;

pub mod Lifecycle;

pub mod Operations;

pub mod TransportType;

/// Transport enumeration.
///
/// Union type wrapping all supported transport implementations.
#[derive(Debug)]
pub enum StrategyTransport {

	/// gRPC-based transport (Mountain/Air communication).
	#[cfg(feature = "grpc")]
	gRPC(gRPCTransport::ChannelgRPCTransport),

	/// IPC transport (same-machine process communication).
	IPC(IPCTransport),

	/// Direct WASM module transport (browser).
	#[cfg(feature = "wasm")]
	WASM(WASMTransportImpl),

	/// JSON-RPC WebSocket transport via Mist (high-frequency Sky to Mountain).
	#[cfg(feature = "websocket")]
	WebSocket(MistTransport),
}

use crate::Transport::Channel::IPCTransport::ChannelIPCTransport as IPCTransport;

#[cfg(feature = "grpc")]
use crate::Transport::Channel::gRPCTransport;

#[cfg(feature = "wasm")]
use crate::Transport::Channel::WASMTransport::ChannelWASMTransport as WASMTransportImpl;

#[cfg(feature = "websocket")]
use crate::Transport::Channel::MistTransport::websocket::MistTransport;

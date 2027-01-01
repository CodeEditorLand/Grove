//! # Transport::Strategy::Transport::Lifecycle::Connect: connect delegation
//!
//! ## Contract
//!
//! - `Enum::connect(&self) -> anyhow::Result<()>`: delegates to the wrapped
//!   transport with its error context.
//!
//! ## Limits
//!
//! - Every delegated call returns `anyhow::Result` (mechanism: `Try_Anyhow`).

impl StrategyTransport {

	/// Connect to the transport
	pub async fn connect(&self) -> anyhow::Result<()> {
		match self {
			#[cfg(feature = "grpc")]
			Self::gRPC(transport) => {
				G!(transport.connect().await |> Try_Anyhow("gRPC connect error: {}"))
			},

			Self::IPC(transport) => {
				G!(transport.connect().await |> Try_Anyhow("IPC connect error: {}"))
			},

			#[cfg(feature = "wasm")]
			Self::WASM(transport) => {
				G!(transport.connect().await |> Try_Anyhow("WASM connect error: {}"))
			},

			#[cfg(feature = "websocket")]
			Self::WebSocket(transport) => {
				G!(transport.connect().await |> Try_Anyhow("WebSocket connect error: {}"))
			},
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

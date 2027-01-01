//! # Transport::Strategy::Transport::Lifecycle::Close: close delegation
//!
//! ## Contract
//!
//! - `Enum::close(&self) -> anyhow::Result<()>`: delegates to the wrapped
//!   transport with its error context.
//!
//! ## Limits
//!
//! - Every delegated call returns `anyhow::Result` (mechanism: `Try_Anyhow`).

impl StrategyTransport {

	/// Close the transport
	pub async fn close(&self) -> anyhow::Result<()> {
		match self {
			#[cfg(feature = "grpc")]
			Self::gRPC(transport) => {
				G!(transport.close().await |> Try_Anyhow("gRPC close error: {}"))
			},

			Self::IPC(transport) => {
				G!(transport.close().await |> Try_Anyhow("IPC close error: {}"))
			},

			#[cfg(feature = "wasm")]
			Self::WASM(transport) => {
				G!(transport.close().await |> Try_Anyhow("WASM close error: {}"))
			},

			#[cfg(feature = "websocket")]
			Self::WebSocket(transport) => {
				G!(transport.close().await |> Try_Anyhow("WebSocket close error: {}"))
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

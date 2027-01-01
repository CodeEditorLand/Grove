//! # Transport::Strategy::Transport::Operations::Send: request/response delegation
//!
//! ## Contract
//!
//! - `Enum::send(&self, request) -> anyhow::Result<Vec<u8>>`: delegates to the
//!   wrapped transport with its error context.
//!
//! ## Limits
//!
//! - Every delegated call returns `anyhow::Result` (mechanism: `Try_Anyhow`).

impl StrategyTransport {

	/// Send a request and receive a response
	pub async fn send(&self, request:&[u8]) -> anyhow::Result<Vec<u8>> {
		match self {
			#[cfg(feature = "grpc")]
			Self::gRPC(transport) => {
				G!(transport.send(request).await |> Try_Anyhow("gRPC send error: {}"))
			},

			Self::IPC(transport) => {
				G!(transport.send(request).await |> Try_Anyhow("IPC send error: {}"))
			},

			#[cfg(feature = "wasm")]
			Self::WASM(transport) => {
				G!(transport.send(request).await |> Try_Anyhow("WASM send error: {}"))
			},

			#[cfg(feature = "websocket")]
			Self::WebSocket(transport) => {
				G!(transport.send(request).await |> Try_Anyhow("WebSocket send error: {}"))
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

//! # Transport::Strategy::Transport::Operations::SendNoResponse: fire-and-forget delegation
//!
//! ## Contract
//!
//! - `Enum::SendNoResponse(&self, data) -> anyhow::Result<()>`: delegates to
//!   the wrapped transport with its error context.
//!
//! ## Limits
//!
//! - Every delegated call returns `anyhow::Result` (mechanism: `Try_Anyhow`).

use crate::Transport::Strategy::Transport::Enum;
use crate::Transport::Strategy::TransportStrategy::Trait as TransportStrategy;

use crate::Transport::Channel::IPCTransport::Struct as IPCTransport;
#[cfg(feature = "grpc")]
use crate::Transport::Channel::GRPCTransport;
#[cfg(feature = "wasm")]
use crate::Transport::Channel::WASMTransport::Struct as WASMTransportImpl;
#[cfg(feature = "websocket")]
use crate::Transport::Channel::MistTransport::websocket::MistTransport;

impl Enum {
	/// Send data without expecting a response
	pub async fn SendNoResponse(&self, data:&[u8]) -> anyhow::Result<()> {
		match self {
			#[cfg(feature = "grpc")]
			Self::gRPC(transport) => {
				G!(transport.SendNoResponse(data).await |> Try_Anyhow("gRPC send error: {}"))
			},

			Self::IPC(transport) => {
				G!(transport.SendNoResponse(data).await |> Try_Anyhow("IPC send error: {}"))
			},

			#[cfg(feature = "wasm")]
			Self::WASM(transport) => {
				G!(transport.SendNoResponse(data).await |> Try_Anyhow("WASM send error: {}"))
			},

			#[cfg(feature = "websocket")]
			Self::WebSocket(transport) => {
				G!(transport.SendNoResponse(data).await |> Try_Anyhow("WebSocket send error: {}"))
			},
		}
	}
}

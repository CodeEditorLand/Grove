//! # Transport::Channel::gRPCTransport: gRPC over HTTP/2
//!
//! ## Contract
//!
//! - `Methods::Construction::{New, WithConfiguration}`: create an unconnected
//!   transport with an empty tonic channel slot and `Disconnected` state.
//! - `connect` moves to `Connecting`, dials the tonic `Endpoint` using the
//!   request and connect timeouts from `TransportConfig` (keepalive is applied
//!   only when `KeepaliveEnabled` is set), stores the channel and moves to
//!   `Connected`; a parse or dial failure stores `Error` and returns
//!   `ConnectionFailed`.
//! - `send` requires a connected transport, moves to `SendPending`, and issues
//!   `Grove.GroveService/ExtensionAPICall` with the raw request bytes in
//!   `APICallRequest.arguments`, the JSON `method` field (default
//!   `transport:send`) in `api_method`, and a correlation id taken from the
//!   JSON request (`correlationID`, `CorrelationID`, `correlation_id` or
//!   `CorrelationIdentifier`) or a fresh UUID. It returns
//!   `APICallResponse.response_data` only when the RPC completed, the response
//!   echoes the same correlation id, and `success` is true; otherwise it moves
//!   to `Error` and returns an explicit `gRPCTransportError`. It never reports
//!   an empty success without a reply.
//! - `SendNoResponse` performs the same RPC, awaits its acknowledgement and
//!   discards the reply: `Proto/Grove.proto` has no one-way RPC.
//! - `close` drops the channel and moves to `Closed`.
//! - `IsConnected()` is a relaxed `AtomicBool` load, never a lock: the trait
//!   method is synchronous and blocking on a tokio lock panics on a runtime
//!   thread. `Methods::Accessors::State() -> TransportState` reports the
//!   lifecycle state.
//! - Lifecycle: `Disconnected -> Connecting -> Connected -> SendPending ->
//!   Reply/Error -> Closed`. `Reply` and `Error` remain sendable while the
//!   channel is usable; a connection-level failure clears the channel and
//!   clears the connected flag.
//! - `Methods::Accessors::GetChannel() -> Result<Channel>` refuses an
//!   unconnected transport (mechanism: `Result` via `ok_or_else`).
//! - Refuses endpoint parse or connection failures (`ConnectionFailed`), a
//!   disconnected transport (`NotConnected`), RPC status failures
//!   (`ReceiveFailed`), a remote `success = false` (`Error`), a correlation id
//!   mismatch (`ReceiveFailed`), and request timeouts (`Timeout`) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - The peer must implement the `GroveService.ExtensionAPICall` RPC; this
//!   transport does not add a raw-bytes service to `Proto/Grove.proto`.
//! - `APICallRequest.extension_id` is left unset: a raw transport request
//!   carries no extension identity, so the peer must resolve it from
//!   `api_method` and `arguments` if it needs one.
//! - `MaximumRetries` and `RetryDelay` are not applied: each request is
//!   attempted once so a retry cannot duplicate a non-idempotent extension API
//!   call.
//! - `SendNoResponse` still waits for the unary RPC acknowledgement and its
//!   `success` flag; it is fire-and-forget only in that the payload is ignored.
//! - On `wasm32` the generated proto bindings are not built, so `send` and
//!   `SendNoResponse` refuse with an explicit error.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Generated`: the generated tonic bindings.
//! - `gRPCTransportError`: the error enum and its conversions.
//! - `Methods`: `Accessors`, `Construction`, `Protocol`, `State`.
//! - `TransportStrategy`: the trait impl.
//! - `Test`: the transport tests.

#[cfg(not(target_arch = "wasm32"))]
#[allow(missing_docs)]
pub mod Generated;

pub mod gRPCTransportError;

pub mod Methods;

pub mod TransportStrategy;

#[cfg(test)]
mod Test;

/// gRPC transport for communication with Mountain and other gRPC services.
#[derive(Clone, Debug)]
pub struct ChannelgRPCTransport {

	/// Connection endpoint address.
	pub(in crate::Transport::Channel::gRPCTransport) Endpoint:String,

	/// gRPC channel (lazily connected).
	pub(in crate::Transport::Channel::gRPCTransport) Channel:
		Arc<RwLock<Option<Channel>>>,

	/// Transport configuration.
	pub(in crate::Transport::Channel::gRPCTransport) Configuration:
		TransportConfig,

	/// Whether the transport is currently connected.
	///
	/// A plain flag, not a `RwLock`: `TransportStrategy::IsConnected` is a
	/// synchronous trait method, so a lock here could only be read by blocking
	/// on it - which panics when the caller is a runtime thread (`send` and
	/// `SendNoResponse` are async). An atomic removes the lock, the panic,
	/// and the false `NotConnected` that a non-blocking `try_read` would
	/// report under contention.
	pub(in crate::Transport::Channel::gRPCTransport) Connected:Arc<AtomicBool>,

	/// Lifecycle state, stored as a `TransportState` byte.
	pub(in crate::Transport::Channel::gRPCTransport) State:Arc<AtomicU8>,

	/// Serialises connect, send and close so state transitions and channel
	/// replacement cannot interleave.
	pub(in crate::Transport::Channel::gRPCTransport) Operation:Arc<Mutex<()>>,

	/// Transport statistics.
	pub(in crate::Transport::Channel::gRPCTransport) Statistics:
		Arc<RwLock<TransportStats>>,
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicU8, Ordering},
};

use async_trait::async_trait;

use tokio::sync::{Mutex, RwLock};

use tonic::transport::{Channel, Endpoint};

#[cfg(not(target_arch = "wasm32"))]
use crate::Transport::Channel::gRPCTransport::Generated::{
	ApiCallRequest,
	ApiCallResponse,
	grove_service_client::GroveServiceClient,
};

use crate::{
	Transport::{
		Strategy::{
			Request::{
				RequestCorrelationID::Fn as RequestCorrelationID,
				RequestMethod::Fn as RequestMethod,
			},
			TransportState::StrategyTransportState as TransportState,
			TransportStats::StrategyTransportStats as TransportStats,
			TransportType::StrategyTransportType as TransportType,
		},
		TransportConfig::TransportConfiguration as TransportConfig,
	},
	dev_log,
};

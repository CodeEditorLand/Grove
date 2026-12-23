//! # Transport::GRPCTransport: gRPC over HTTP/2
//!
//! ## Contract
//!
//! - `Struct::New(Address: &str) -> Result<Self>` and
//!   `Struct::WithConfiguration(Address: &str, Configuration: TransportConfig)
//!   -> Result<Self>`: create an unconnected transport with an empty tonic
//!   channel slot and `Disconnected` state.
//! - `connect` moves to `Connecting`, dials the tonic `Endpoint` using the
//!   request and connect timeouts from `TransportConfig` (keepalive is applied
//!   only when `KeepaliveEnabled` is set), stores the channel and moves to
//!   `Connected`; a parse or dial failure stores `Error` and returns
//!   `ConnectionFailed`.
//! - `send` requires a connected transport, moves to `SendPending`, and issues
//!   `Grove.GroveService/ExtensionApiCall` with the raw request bytes in
//!   `ApiCallRequest.arguments`, the JSON `method` field (default
//!   `transport:send`) in `api_method`, and a correlation id taken from the
//!   JSON request (`correlationId`, `CorrelationId`, `correlation_id` or
//!   `CorrelationIdentifier`) or a fresh UUID. It returns
//!   `ApiCallResponse.response_data` only when the RPC completed, the response
//!   echoes the same correlation id, and `success` is true; otherwise it moves
//!   to `Error` and returns an explicit `GRPCTransportError`. It never reports
//!   an empty success without a reply.
//! - `SendNoResponse` performs the same RPC, awaits its acknowledgement and
//!   discards the reply: `Proto/Grove.proto` has no one-way RPC.
//! - `close` drops the channel and moves to `Closed`.
//! - `IsConnected()` is a relaxed `AtomicBool` load, never a lock: the trait
//!   method is synchronous and blocking on a tokio lock panics on a runtime
//!   thread. `State() -> TransportState` reports the lifecycle state.
//! - Lifecycle: `Disconnected -> Connecting -> Connected -> SendPending ->
//!   Reply/Error -> Closed`. `Reply` and `Error` remain sendable while the
//!   channel is usable; a connection-level failure clears the channel and
//!   clears the connected flag.
//! - `GetChannel() -> Result<Channel>` refuses an unconnected transport
//!   (mechanism: `Result` via `ok_or_else`).
//! - Refuses endpoint parse or connection failures (`ConnectionFailed`), a
//!   disconnected transport (`NotConnected`), RPC status failures
//!   (`ReceiveFailed`), a remote `success = false` (`Error`), a correlation id
//!   mismatch (`ReceiveFailed`), and request timeouts (`Timeout`) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - The peer must implement the `GroveService.ExtensionApiCall` RPC; this
//!   transport does not add a raw-bytes service to `Proto/Grove.proto`.
//! - `ApiCallRequest.extension_id` is left unset: a raw transport request
//!   carries no extension identity, so the peer must resolve it from
//!   `api_method` and `arguments` if it needs one.
//! - `MaximumRetries` and `RetryDelay` are not applied: each request is
//!   attempted once so a retry cannot duplicate a non-idempotent extension API
//!   call.
//! - `SendNoResponse` still waits for the unary RPC acknowledgement and its
//!   `success` flag; it is fire-and-forget only in that the payload is ignored.
//! - On `wasm32` the generated proto bindings are not built, so `send` and
//!   `SendNoResponse` refuse with an explicit error.

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicU8, Ordering},
};

use async_trait::async_trait;
use tokio::sync::{Mutex, RwLock};
use tonic::transport::{Channel, Endpoint};

#[cfg(not(target_arch = "wasm32"))]
use crate::Transport::GRPCTransport::Generated::{
	ApiCallRequest,
	ApiCallResponse,
	grove_service_client::GroveServiceClient,
};
use crate::{
	Transport::{
		Strategy::{
			RequestCorrelationId,
			RequestMethod,
			TransportState,
			TransportStats,
			TransportStrategy,
			TransportType,
		},
		TransportConfig,
	},
	dev_log,
};

/// Generated tonic bindings for `Proto/Grove.proto`.
#[cfg(not(target_arch = "wasm32"))]
#[allow(missing_docs)]
pub mod Generated {
	include!(concat!(env!("OUT_DIR"), "/grove.rs"));
}

/// gRPC transport for communication with Mountain and other gRPC services.
#[derive(Clone, Debug)]
pub struct Struct {
	/// Connection endpoint address.
	Endpoint:String,

	/// gRPC channel (lazily connected).
	Channel:Arc<RwLock<Option<Channel>>>,

	/// Transport configuration.
	Configuration:TransportConfig,

	/// Whether the transport is currently connected.
	///
	/// A plain flag, not a `RwLock`: `TransportStrategy::IsConnected` is a
	/// synchronous trait method, so a lock here could only be read by blocking
	/// on it - which panics when the caller is a runtime thread (`send` and
	/// `SendNoResponse` are async). An atomic removes the lock, the panic,
	/// and the false `NotConnected` that a non-blocking `try_read` would
	/// report under contention.
	Connected:Arc<AtomicBool>,

	/// Lifecycle state, stored as a `TransportState` byte.
	State:Arc<AtomicU8>,

	/// Serialises connect, send and close so state transitions and channel
	/// replacement cannot interleave.
	Operation:Arc<Mutex<()>>,

	/// Transport statistics.
	Statistics:Arc<RwLock<TransportStats>>,
}

impl Struct {
	/// Creates a new gRPC transport with the given address.
	pub fn New(Address:&str) -> anyhow::Result<Self> {
		Ok(Self {
			Channel:Arc::new(RwLock::new(None)),
			Configuration:TransportConfig::default(),
			Connected:Arc::new(AtomicBool::new(false)),
			Endpoint:Address.to_string(),
			Operation:Arc::new(Mutex::new(())),
			State:Arc::new(AtomicU8::new(
				TransportState::Disconnected.Encode(),
			)),
			Statistics:Arc::new(RwLock::new(TransportStats::default())),
		})
	}

	/// Creates a new gRPC transport with custom configuration.
	pub fn WithConfiguration(
		Address:&str,

		Configuration:TransportConfig,
	) -> anyhow::Result<Self> {
		Ok(Self {
			Channel:Arc::new(RwLock::new(None)),
			Configuration,
			Connected:Arc::new(AtomicBool::new(false)),
			Endpoint:Address.to_string(),
			Operation:Arc::new(Mutex::new(())),
			State:Arc::new(AtomicU8::new(
				TransportState::Disconnected.Encode(),
			)),
			Statistics:Arc::new(RwLock::new(TransportStats::default())),
		})
	}

	/// Returns the connection endpoint address.
	pub fn Address(&self) -> &str { &self.Endpoint }

	/// Returns the current transport lifecycle state.
	pub fn State(&self) -> TransportState {
		TransportState::Decode(self.State.load(Ordering::Acquire))
	}

	/// Returns the active gRPC channel.
	///
	/// # Errors
	///
	/// Returns an error when no channel is stored (the transport has not
	/// connected or has been closed).
	pub async fn GetChannel(&self) -> anyhow::Result<Channel> {
		self.Channel
			.read()
			.await
			.as_ref()
			.cloned()
			.ok_or_else(|| anyhow::anyhow!("gRPC channel not connected"))
	}

	/// Returns a snapshot of transport statistics.
	pub async fn Statistics(&self) -> TransportStats {
		self.Statistics.read().await.clone()
	}

	/// Stores a lifecycle state.
	fn SetState(&self, State:TransportState) {
		self.State.store(State.Encode(), Ordering::Release);
	}

	/// Refuses a send when the transport has no usable channel.
	fn EnsureSendable(&self) -> Result<(), GRPCTransportError> {
		if !self.IsConnected() || !self.State().IsUsable() {
			return Err(GRPCTransportError::NotConnected);
		}

		Ok(())
	}

	/// Drops the channel and clears the connected flag after a
	/// connection-level failure.
	async fn MarkConnectionLost(&self) {
		*self.Channel.write().await = None;

		self.Connected.store(false, Ordering::Relaxed);
	}

	/// Builds an endpoint from the address string.
	///
	/// An address without a URI scheme is treated as plain HTTP so the default
	/// `127.0.0.1:50050` form dials like `http://127.0.0.1:50050`.
	fn BuildEndpoint(&self) -> anyhow::Result<Endpoint> {
		let Address = if self.Endpoint.contains("://")
			|| self.Endpoint.starts_with("unix:")
		{
			self.Endpoint.clone()
		} else {
			format!("http://{}", self.Endpoint)
		};

		let mut EndpointValue = Endpoint::from_shared(Address)?
			.timeout(self.Configuration.RequestTimeout)
			.connect_timeout(self.Configuration.ConnectionTimeout);

		if self.Configuration.KeepaliveEnabled {
			EndpointValue = EndpointValue
				.tcp_keepalive(Some(self.Configuration.KeepaliveInterval));
		}

		Ok(EndpointValue)
	}

	/// Performs one `ExtensionApiCall` RPC and returns the correlated reply
	/// bytes.
	async fn SendRequest(
		&self,

		request:&[u8],
	) -> Result<Vec<u8>, GRPCTransportError> {
		#[cfg(not(target_arch = "wasm32"))]
		{
			let ChannelValue = self
				.GetChannel()
				.await
				.map_err(|_| GRPCTransportError::NotConnected)?;

			let mut Client = GroveServiceClient::new(ChannelValue);

			let CorrelationId = RequestCorrelationId(request);

			let ApiMethod = RequestMethod(request);

			let ApiRequest = ApiCallRequest {
				arguments:request.to_vec(),

				api_method:ApiMethod,

				correlation_id:CorrelationId.clone(),

				extension_id:None,
			};

			let Call = async {
				let Response = Client
					.extension_api_call(tonic::Request::new(ApiRequest))
					.await
					.map_err(|Status| {
						if Status.code() == tonic::Code::DeadlineExceeded {
							GRPCTransportError::Timeout
						} else if Status.code() == tonic::Code::Unavailable {
							GRPCTransportError::ConnectionFailed(
								Status.to_string(),
							)
						} else {
							GRPCTransportError::ReceiveFailed(
								Status.to_string(),
							)
						}
					})?;

				Ok::<ApiCallResponse, GRPCTransportError>(Response.into_inner())
			};

			let Response = match tokio::time::timeout(
				self.Configuration.RequestTimeout,
				Call,
			)
			.await
			{
				Ok(Result) => Result?,

				Err(_) => return Err(GRPCTransportError::Timeout),
			};

			if Response.correlation_id != CorrelationId {
				return Err(GRPCTransportError::ReceiveFailed(format!(
					"correlation id mismatch: expected {}, received {}",
					CorrelationId, Response.correlation_id
				)));
			}

			if !Response.success {
				let ErrorMessage = if Response.error_message.is_empty() {
					"remote call reported failure without a message".to_string()
				} else {
					Response.error_message.clone()
				};

				return Err(GRPCTransportError::Error(ErrorMessage));
			}

			Ok(Response.response_data)
		}

		#[cfg(target_arch = "wasm32")]
		{
			let _ = request;

			Err(GRPCTransportError::Error(
				"gRPC transport is not available on wasm32 targets".to_string(),
			))
		}
	}
}

#[async_trait]
impl TransportStrategy for Struct {
	type Error = GRPCTransportError;

	async fn connect(&self) -> Result<(), Self::Error> {
		let _Operation = self.Operation.lock().await;

		dev_log!("grpc", "Connecting to gRPC endpoint: {}", self.Endpoint);

		self.SetState(TransportState::Connecting);

		self.Connected.store(false, Ordering::Relaxed);

		*self.Channel.write().await = None;

		let EndpointValue = match self.BuildEndpoint() {
			Ok(EndpointValue) => EndpointValue,

			Err(Error) => {
				self.SetState(TransportState::Error);

				return Err(GRPCTransportError::ConnectionFailed(
					Error.to_string(),
				));
			},
		};

		let ChannelValue = match EndpointValue.connect().await {
			Ok(ChannelValue) => ChannelValue,

			Err(Error) => {
				self.SetState(TransportState::Error);

				return Err(GRPCTransportError::ConnectionFailed(
					Error.to_string(),
				));
			},
		};

		*self.Channel.write().await = Some(ChannelValue);
		self.Connected.store(true, Ordering::Relaxed);

		self.SetState(TransportState::Connected);

		dev_log!("grpc", "gRPC connection established: {}", self.Endpoint);

		Ok(())
	}

	async fn send(&self, request:&[u8]) -> Result<Vec<u8>, Self::Error> {
		let Start = std::time::Instant::now();

		let _Operation = self.Operation.lock().await;

		self.EnsureSendable()?;

		self.SetState(TransportState::SendPending);

		dev_log!("grpc", "Sending gRPC request ({} bytes)", request.len());

		match self.SendRequest(request).await {
			Ok(Response) => {
				let LatencyMicroseconds = Start.elapsed().as_micros() as u64;

				let mut Stats = self.Statistics.write().await;

				Stats.RecordSent(request.len() as u64, LatencyMicroseconds);

				Stats.RecordReceived(Response.len() as u64);

				drop(Stats);

				self.SetState(TransportState::Reply);

				dev_log!(
					"grpc",
					"gRPC request completed in {}µs",
					LatencyMicroseconds
				);

				Ok(Response)
			},

			Err(Error) => {
				if Error.IsConnectionLost() {
					self.MarkConnectionLost().await;
				}

				let mut Stats = self.Statistics.write().await;

				Stats.RecordError();

				drop(Stats);

				self.SetState(TransportState::Error);

				dev_log!("grpc", "gRPC request failed: {}", Error);

				Err(Error)
			},
		}
	}

	async fn SendNoResponse(&self, data:&[u8]) -> Result<(), Self::Error> {
		let Start = std::time::Instant::now();

		let _Operation = self.Operation.lock().await;

		self.EnsureSendable()?;

		self.SetState(TransportState::SendPending);

		dev_log!("grpc", "Sending gRPC notification ({} bytes)", data.len());

		match self.SendRequest(data).await {
			Ok(_Response) => {
				let LatencyMicroseconds = Start.elapsed().as_micros() as u64;

				let mut Stats = self.Statistics.write().await;

				Stats.RecordSent(data.len() as u64, LatencyMicroseconds);

				drop(Stats);

				self.SetState(TransportState::Reply);

				Ok(())
			},

			Err(Error) => {
				if Error.IsConnectionLost() {
					self.MarkConnectionLost().await;
				}

				let mut Stats = self.Statistics.write().await;

				Stats.RecordError();

				drop(Stats);

				self.SetState(TransportState::Error);

				dev_log!("grpc", "gRPC notification failed: {}", Error);

				Err(Error)
			},
		}
	}

	async fn close(&self) -> Result<(), Self::Error> {
		let _Operation = self.Operation.lock().await;

		dev_log!("grpc", "Closing gRPC connection: {}", self.Endpoint);

		*self.Channel.write().await = None;
		self.Connected.store(false, Ordering::Relaxed);

		self.SetState(TransportState::Closed);

		dev_log!("grpc", "gRPC connection closed: {}", self.Endpoint);

		Ok(())
	}

	fn IsConnected(&self) -> bool { self.Connected.load(Ordering::Relaxed) }

	fn TransportType(&self) -> TransportType { TransportType::gRPC }
}

/// gRPC transport error variants.
#[derive(Debug, thiserror::Error)]
pub enum GRPCTransportError {
	/// Failed to establish connection to gRPC server
	#[error("Connection failed: {0}")]
	ConnectionFailed(String),

	/// Failed to send message to gRPC server
	#[error("Send failed: {0}")]
	SendFailed(String),

	/// Failed to receive message from gRPC server
	#[error("Receive failed: {0}")]
	ReceiveFailed(String),

	/// Transport is not connected
	#[error("Not connected")]
	NotConnected,

	/// Operation timed out
	#[error("Timeout")]
	Timeout,

	/// Generic gRPC error
	#[error("gRPC error: {0}")]
	Error(String),
}

impl GRPCTransportError {
	/// Returns `true` when the error means the channel can no longer be used.
	fn IsConnectionLost(&self) -> bool {
		matches!(self, Self::NotConnected | Self::ConnectionFailed(_))
	}
}

impl From<tonic::transport::Error> for GRPCTransportError {
	fn from(Error:tonic::transport::Error) -> Self {
		GRPCTransportError::ConnectionFailed(Error.to_string())
	}
}

impl From<tonic::Status> for GRPCTransportError {
	fn from(Status:tonic::Status) -> Self {
		GRPCTransportError::Error(Status.to_string())
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	/// Asserts a new transport keeps the address it was constructed with.
	#[test]
	fn TestgRPCTransportCreation() {
		let Result = Struct::New("127.0.0.1:50050");

		assert!(Result.is_ok());

		assert_eq!(Result.unwrap().Address(), "127.0.0.1:50050");
	}

	/// Asserts a new transport starts disconnected.
	#[tokio::test]
	async fn TestgRPCTransportNotConnected() {
		assert!(!Struct::New("127.0.0.1:50050").unwrap().IsConnected());
	}
}

//! # Transport::Strategy: the transport contract for Grove
//!
//! ## Contract
//!
//! - `TransportStrategy`: `connect`, `send`, `SendNoResponse`, `close`,
//!   `IsConnected` and `TransportType`, with an associated `Error` type. `send`
//!   and `SendNoResponse` perform real transport I/O; a strategy never returns
//!   an empty success without a reply.
//! - `TransportState`: the lifecycle states `Disconnected`, `Connecting`,
//!   `Connected`, `SendPending`, `Reply`, `Error` and `Closed`; `Display`
//!   prints their lower-case names and `IsUsable` accepts `Connected`, `Reply`
//!   and `Error` as states from which a send may start.
//! - `TransportType`: the `gRPC`, `IPC`, `WASM`, `WebSocket` and `Unknown`
//!   variants; `Display` prints `grpc`, `ipc`, `wasm`, `websocket` or
//!   `unknown`; `FromStr` accepts `grpc`, `ipc`, `wasm`, `websocket` and `ws`
//!   and refuses anything else (mechanism: `Result`).
//! - `Transport`: the enum wrapping the four strategy implementations;
//!   `TransportType`, `connect`, `send`, `SendNoResponse`, `close` and
//!   `IsConnected` delegate to the wrapped transport, and the `As*` accessors
//!   return the matching variant or `None`. `Default` builds a gRPC transport
//!   at `127.0.0.1:50050` (falling back to `0.0.0.0:50050`) when the `grpc`
//!   feature is enabled; without that feature it builds the platform IPC
//!   transport.
//! - `TransportMessage`: `new` assigns a UUID and Unix timestamp, `ToBytes` and
//!   `FromBytes` serialize through JSON; `TransportStats` records sent,
//!   received and error counts and the running average latency.
//! - `RequestCorrelationId(Request)` and `RequestMethod(Request)`: read the
//!   JSON correlation id and `method` fields used by the gRPC and IPC
//!   transports; the correlation id falls back to a fresh UUID and the method
//!   to `transport:send`.
//! - Refuses an unknown transport name in `TransportType::from_str` (mechanism:
//!   `Result`), and every delegated call returns `anyhow::Result` with the
//!   variant's error context (mechanism: `Try_Anyhow`).
//!
//! ## Limits
//!
//! - `Transport` does not expose an accessor for the WebSocket variant.
//! - `Transport::Default` panics if both gRPC constructors fail (mechanism:
//!   `expect`), which the current constructor never does.
//! - Without the `grpc` feature, `Transport::Default` panics if the platform
//!   has no IPC transport (mechanism: `expect`).
//! - `TransportStats::RecordSent` updates the average latency with an integer
//!   running average; it does not track a histogram.

use std::fmt;

use async_trait::async_trait;
use bytes::Bytes;
use serde::{Deserialize, Serialize};

use crate::Transport::IPCTransport::IPCTransport;
#[cfg(feature = "grpc")]
use crate::Transport::GRPCTransport;
#[cfg(feature = "wasm")]
use crate::Transport::WASMTransport::WASMTransportImpl;
#[cfg(feature = "websocket")]
use crate::Transport::MistTransport::websocket::MistTransport;

/// Transport strategy trait
///
/// All transport implementations must implement this trait to provide
/// a common interface for connecting, sending, and closing connections.
#[async_trait]
pub trait TransportStrategy: Send + Sync {
	/// Error type for this transport
	type Error: std::error::Error + Send + Sync + 'static;

	/// Connect to the transport endpoint
	async fn connect(&self) -> Result<(), Self::Error>;

	/// Send a request and receive a response
	async fn send(&self, request:&[u8]) -> Result<Vec<u8>, Self::Error>;

	/// Send data without expecting a response (fire and forget)
	async fn SendNoResponse(&self, data:&[u8]) -> Result<(), Self::Error>;

	/// Close the transport connection
	async fn close(&self) -> Result<(), Self::Error>;

	/// Check if the transport is connected
	fn IsConnected(&self) -> bool;

	/// Get the transport type identifier
	fn TransportType(&self) -> TransportType;
}

/// Transport type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransportType {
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

impl fmt::Display for TransportType {
	fn fmt(&self, f:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::gRPC => write!(f, "grpc"),

			Self::IPC => write!(f, "ipc"),

			Self::WASM => write!(f, "wasm"),

			Self::WebSocket => write!(f, "websocket"),

			Self::Unknown => write!(f, "unknown"),
		}
	}
}

impl std::str::FromStr for TransportType {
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

/// Lifecycle state of a transport.
///
/// The state machine is `Disconnected -> Connecting -> Connected ->
/// SendPending -> Reply/Error -> Closed`. `Reply` and `Error` are post-send
/// states; a transport whose connection is still usable may start another send
/// from either one. `Closed` is reached by `close`; `connect` may start again
/// from any non-connecting state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TransportState {
	/// No connection is open.
	Disconnected,

	/// A connection attempt is in progress.
	Connecting,

	/// A connection is open and ready for a send.
	Connected,

	/// A send is in progress and waiting for its reply.
	SendPending,

	/// The last send returned a reply.
	Reply,

	/// The last send failed, or a connection attempt failed.
	Error,

	/// The transport was closed.
	Closed,
}

impl TransportState {
	/// Encodes the state as the byte stored in an atomic.
	pub(crate) fn Encode(self) -> u8 { self as u8 }

	/// Decodes a state byte; an unknown value reads as `Disconnected`.
	pub(crate) fn Decode(Value:u8) -> Self {
		match Value {
			0 => Self::Disconnected,

			1 => Self::Connecting,

			2 => Self::Connected,

			3 => Self::SendPending,

			4 => Self::Reply,

			5 => Self::Error,

			6 => Self::Closed,

			_ => Self::Disconnected,
		}
	}

	/// Returns `true` when a new send may start from this state.
	pub(crate) fn IsUsable(self) -> bool {
		matches!(self, Self::Connected | Self::Reply | Self::Error)
	}
}

impl fmt::Display for TransportState {
	fn fmt(&self, f:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Disconnected => write!(f, "disconnected"),

			Self::Connecting => write!(f, "connecting"),

			Self::Connected => write!(f, "connected"),

			Self::SendPending => write!(f, "send-pending"),

			Self::Reply => write!(f, "reply"),

			Self::Error => write!(f, "error"),

			Self::Closed => write!(f, "closed"),
		}
	}
}

/// Transport enumeration.
///
/// Union type wrapping all supported transport implementations.
#[derive(Debug)]
pub enum Transport {
	/// gRPC-based transport (Mountain/Air communication).
	#[cfg(feature = "grpc")]
	gRPC(GRPCTransport::Struct),

	/// IPC transport (same-machine process communication).
	IPC(IPCTransport),

	/// Direct WASM module transport (browser).
	#[cfg(feature = "wasm")]
	WASM(WASMTransportImpl),

	/// JSON-RPC WebSocket transport via Mist (high-frequency Sky to Mountain).
	#[cfg(feature = "websocket")]
	WebSocket(MistTransport),
}

impl Transport {
	/// Get the transport type
	pub fn TransportType(&self) -> TransportType {
		match self {
			#[cfg(feature = "grpc")]
			Self::gRPC(_) => TransportType::gRPC,

			Self::IPC(_) => TransportType::IPC,

			#[cfg(feature = "wasm")]
			Self::WASM(_) => TransportType::WASM,

			#[cfg(feature = "websocket")]
			Self::WebSocket(_) => TransportType::WebSocket,
		}
	}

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

	/// Check if the transport is connected
	pub fn IsConnected(&self) -> bool {
		match self {
			#[cfg(feature = "grpc")]
			Self::gRPC(transport) => transport.IsConnected(),

			Self::IPC(transport) => transport.IsConnected(),

			#[cfg(feature = "wasm")]
			Self::WASM(transport) => transport.IsConnected(),

			#[cfg(feature = "websocket")]
			Self::WebSocket(transport) => transport.IsConnected(),
		}
	}

	/// Get gRPC transport reference (if applicable)
	#[cfg(feature = "grpc")]
	pub fn AsgRPC(&self) -> Option<&GRPCTransport::Struct> {
		match self {
			Self::gRPC(Transport) => Some(Transport),

			_ => None,
		}
	}

	/// Returns the IPC transport reference if this is an IPC transport.
	pub fn AsIPC(&self) -> Option<&IPCTransport> {
		match self {
			Self::IPC(Transport) => Some(Transport),

			_ => None,
		}
	}

	/// Get WASM transport reference (if applicable)
	#[cfg(feature = "wasm")]
	pub fn AsWASM(&self) -> Option<&WASMTransportImpl> {
		match self {
			Self::WASM(transport) => Some(transport),

			_ => None,
		}
	}
}

impl Default for Transport {
	fn default() -> Self {
		#[cfg(feature = "grpc")]
		{
			return Self::gRPC(
				GRPCTransport::Struct::New("127.0.0.1:50050").unwrap_or_else(
					|_| {
						GRPCTransport::Struct::New("0.0.0.0:50050")
							.expect("Failed to create default gRPC transport")
					},
				),
			);
		}

		#[cfg(not(feature = "grpc"))]
		{
			Self::IPC(
				IPCTransport::IPCTransport::New()
					.expect("Failed to create default IPC transport"),
			)
		}
	}
}

impl fmt::Display for Transport {
	fn fmt(&self, f:&mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "Transport({})", self.TransportType())
	}
}

/// Transport message wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransportMessage {
	/// Message type identifier
	pub message_type:String,

	/// Message ID for correlation
	pub message_id:String,

	/// Timestamp (Unix epoch)
	pub timestamp:u64,

	/// Message payload
	pub payload:Bytes,

	/// Optional metadata
	pub metadata:Option<serde_json::Value>,
}

impl TransportMessage {
	/// Create a new transport message
	pub fn new(message_type:impl Into<String>, payload:Bytes) -> Self {
		Self {
			message_id:uuid::Uuid::new_v4().to_string(),

			message_type:message_type.into(),

			metadata:None,

			payload,

			timestamp:G!(Since(std::time::SystemTime::now())),
		}
	}

	/// Set metadata for the message
	pub fn WithMetadata(mut self, metadata:serde_json::Value) -> Self {
		self.metadata = Some(metadata);

		self
	}

	/// Serialize the message to bytes.
	///
	/// # Errors
	///
	/// Returns an error if JSON serialization fails.
	pub fn ToBytes(&self) -> anyhow::Result<Bytes> {
		G!(serde_json::to_vec(self).map(Bytes::from) |> Try_Anyhow("{}"))
	}

	/// Deserialize message from bytes.
	///
	/// # Errors
	///
	/// Returns an error if the bytes are not a valid JSON `TransportMessage`.
	pub fn FromBytes(bytes:&[u8]) -> anyhow::Result<Self> {
		G!(serde_json::from_slice(bytes) |> Try_Anyhow("{}"))
	}
}

/// Returns the caller-supplied correlation id from a JSON request, or a fresh
/// UUID when the request carries none.
///
/// Reads `correlationId`, `CorrelationId`, `correlation_id` and
/// `CorrelationIdentifier` in that order; a non-string or absent value is
/// ignored. A generated UUID is used instead of a domain `id` field so two
/// requests carrying the same handle cannot share a correlation id.
pub(crate) fn RequestCorrelationId(Request:&[u8]) -> String {
	let Parsed = serde_json::from_slice::<serde_json::Value>(Request).ok();

	Parsed
		.as_ref()
		.and_then(|Value| {
			[
				"correlationId",
				"CorrelationId",
				"correlation_id",
				"CorrelationIdentifier",
			]
			.iter()
			.find_map(|Key| {
				Value
					.get(*Key)
					.and_then(serde_json::Value::as_str)
					.map(|Text| Text.to_string())
			})
		})
		.unwrap_or_else(|| uuid::Uuid::new_v4().to_string())
}

/// Returns the JSON `method` field of a request, or `transport:send` when the
/// request is not a JSON object with a string `method`.
pub(crate) fn RequestMethod(Request:&[u8]) -> String {
	serde_json::from_slice::<serde_json::Value>(Request)
		.ok()
		.and_then(|Value| {
			Value
				.get("method")
				.and_then(serde_json::Value::as_str)
				.map(|Text| Text.to_string())
		})
		.unwrap_or_else(|| "transport:send".to_string())
}

/// Transport statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransportStats {
	/// Number of messages sent
	pub messages_sent:u64,

	/// Number of messages received
	pub messages_received:u64,

	/// Number of errors encountered
	pub errors:u64,

	/// Total bytes sent
	pub bytes_sent:u64,

	/// Total bytes received
	pub bytes_received:u64,

	/// Average latency in microseconds
	pub avg_latency_us:u64,

	/// Connection uptime in seconds
	pub uptime_seconds:u64,
}

impl TransportStats {
	/// Update statistics with a sent message
	pub fn RecordSent(&mut self, bytes:u64, latency_us:u64) {
		self.messages_sent += 1;

		self.bytes_sent += bytes;

		// Update average latency
		if self.messages_sent > 0 {
			self.avg_latency_us =
				(self.avg_latency_us * (self.messages_sent - 1) + latency_us)
					/ self.messages_sent;
		}
	}

	/// Update statistics with a received message
	pub fn RecordReceived(&mut self, bytes:u64) {
		self.messages_received += 1;

		self.bytes_received += bytes;
	}

	/// Record an error
	pub fn RecordError(&mut self) { self.errors += 1; }
}

#[cfg(test)]
mod Test {
	use super::*;

	/// Asserts `Display` renders the `grpc`, `ipc` and `wasm` names.
	#[test]
	fn test_transport_type_to_string() {
		assert_eq!(TransportType::gRPC.to_string(), "grpc");

		assert_eq!(TransportType::IPC.to_string(), "ipc");

		assert_eq!(TransportType::WASM.to_string(), "wasm");
	}

	/// Asserts `FromStr` parses the known names and refuses `unknown`.
	#[test]
	fn test_transport_type_from_str() {
		assert_eq!(
			"grpc".parse::<TransportType>().unwrap(),
			TransportType::gRPC
		);

		assert_eq!("ipc".parse::<TransportType>().unwrap(), TransportType::IPC);

		assert_eq!(
			"wasm".parse::<TransportType>().unwrap(),
			TransportType::WASM
		);

		assert!("unknown".parse::<TransportType>().is_err());
	}

	/// Asserts `Transport`'s `Display` output contains `Transport`.
	#[test]
	fn test_transport_display() {
		// Create a dummy transport to test Display implementation
		let transport = Transport::default();

		assert!(format!("{}", transport).contains("Transport"));
	}

	/// Asserts `new` records the type, payload and a non-empty message ID.
	#[test]
	fn test_transport_message_creation() {
		let message = TransportMessage::new("test_type", Bytes::from("hello"));

		assert_eq!(message.message_type, "test_type");

		assert_eq!(message.payload, Bytes::from("hello"));

		assert!(!message.message_id.is_empty());
	}

	/// Asserts a message round-trips through `ToBytes` and `FromBytes`.
	#[test]
	fn test_transport_message_serialization() {
		let message = TransportMessage::new("test", Bytes::from("data"));

		let bytes = message.ToBytes().unwrap();

		let deserialized = TransportMessage::FromBytes(&bytes).unwrap();

		assert_eq!(deserialized.message_type, message.message_type);

		assert_eq!(deserialized.payload, message.payload);
	}

	/// Asserts sent, received and error counters and the first latency value.
	#[test]
	fn test_transport_stats() {
		let mut stats = TransportStats::default();

		stats.RecordSent(100, 1000);

		stats.RecordReceived(50);

		stats.RecordError();

		assert_eq!(stats.messages_sent, 1);

		assert_eq!(stats.messages_received, 1);

		assert_eq!(stats.errors, 1);

		assert_eq!(stats.bytes_sent, 100);

		assert_eq!(stats.bytes_received, 50);

		assert_eq!(stats.avg_latency_us, 1000);
	}
}

//! # Protocol: communication with Mountain and other services
//!
//! ## Contract
//!
//! - Declares the inline `SpineConnection` module and defines the protocol
//!   constants, `ProtocolConfig`, `MessageType` and `ProtocolError`.
//! - `ProtocolConfig::default()`: version `1.0.0`, endpoint `127.0.0.1:50050`,
//!   5000 ms timeout, 30 s heartbeat and 8192-byte buffer; TLS and compression
//!   disabled.
//! - `MessageType::AsU32` and `FromU32` map the seven variants to `0..=6`;
//!   `FromU32` returns `None` outside that range.
//! - Refuses an unknown numeric message type (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `SpineConnectionImpl::Connect` sets the state to `Connected` and stamps
//!   the heartbeat without opening a channel; `SendRequest` only checks that
//!   state and returns an empty payload.
//! - The EchoAction methods are compiled only with the `grove_echo` feature.
//! - The inline `SpineConnection` module holds several independent definitions
//!   in this file rather than in separate files.

pub mod SpineConnection {
	//! # Protocol::SpineConnection: gRPC connection to Mountain
	//!
	//! ## Contract
	//!
	//! - `SpineConnectionImpl::new(<Config>) -> Self`: starts `Disconnected`
	//!   with default heartbeat config and zeroed metrics.
	//! - `Connect` and `Disconnect` set the state and log; `SendRequest`
	//!   returns `Err` unless the state is `Connected`, otherwise records
	//!   metrics and returns an empty `Vec`.
	//! - `SendEchoAction` refuses a disconnected state or an unconnected Echo
	//!   client (mechanism: `Result`); with `grove_echo`, `ConnectEchoClient`
	//!   opens a tonic channel and stores the client.
	//! - `MUST` keep `ConnectionMetrics` updated on each successful
	//!   `SendRequest`.
	//!
	//! ## Limits
	//!
	//! - `Connect` performs no network I/O; it only flips the state to
	//!   `Connected`.
	//! - `SendRequest` does not transmit the payload and returns an empty
	//!   `Vec`.
	//! - `ConnectEchoClient`, `SendEchoAction`, `SendRPCViaEcho`,
	//!   `SendEventViaEcho` and `IsEchoAvailable` exist only under
	//!   `grove_echo`.

	use std::sync::Arc;

	use anyhow::Result;

	use tokio::sync::RwLock;

	use crate::{Protocol::ProtocolConfig, dev_log};

	#[cfg(feature = "grove_echo")]
	use crate::vine::generated::vine::{
		EchoAction,
		EchoActionResponse,
		echo_action_service_client::EchoActionServiceClient,
	};

	/// Connection state for Spine connection
	#[derive(Debug, Clone, Copy, PartialEq)]
	pub enum ConnectionState {
		/// Disconnected from Spine
		Disconnected,

		/// Currently connecting to Spine
		Connecting,

		/// Connected to Spine
		Connected,

		/// Error state
		Error,
	}

	/// Heartbeat configuration for connection monitoring
	#[derive(Clone, Debug)]
	pub struct HeartbeatConfig {
		/// Interval between heartbeats in seconds
		pub interval_seconds:u64,

		/// Maximum number of missed heartbeats before considering connection
		/// lost
		pub max_missed:u32,

		/// Whether heartbeat is enabled
		pub enabled:bool,
	}

	/// Default heartbeat configuration: enabled, 30-second interval, three
	/// misses.
	impl Default for HeartbeatConfig {
		fn default() -> Self {
			Self { enabled:true, interval_seconds:30, max_missed:3 }
		}
	}

	/// Connection metrics for monitoring
	#[derive(Clone, Debug, Default)]
	pub struct ConnectionMetrics {
		/// Total number of requests sent
		pub total_requests:u64,

		/// Number of successful requests
		pub successful_requests:u64,

		/// Number of failed requests
		pub failed_requests:u64,

		/// Connection uptime in seconds
		pub uptime_seconds:u64,

		/// Number of reconnection attempts
		pub reconnections:u64,
	}

	/// Spine connection implementation
	pub struct SpineConnectionImpl {
		/// Protocol configuration
		config:Arc<RwLock<ProtocolConfig>>,

		/// Current connection state
		state:Arc<RwLock<ConnectionState>>,

		#[cfg(feature = "grove_echo")]
		/// Echo client for testing
		echo_client:Option<EchoActionServiceClient<tonic::transport::Channel>>,

		/// Heartbeat configuration
		heartbeat_config:HeartbeatConfig,

		/// Timestamp of the last heartbeat
		last_heartbeat:Arc<RwLock<chrono::DateTime<chrono::Utc>>>,

		/// Connection metrics
		metrics:Arc<RwLock<ConnectionMetrics>>,
	}

	impl SpineConnectionImpl {
		/// Create a new Spine connection
		///
		/// # Arguments
		///
		/// * `config` - Protocol configuration
		///
		/// # Returns
		///
		/// A new SpineConnectionImpl instance
		pub fn new(config:ProtocolConfig) -> Self {
			Self {
				config:Arc::new(RwLock::new(config)),

				#[cfg(feature = "grove_echo")]
				echo_client:None,

				heartbeat_config:HeartbeatConfig::default(),

				last_heartbeat:Arc::new(RwLock::new(chrono::Utc::now())),

				metrics:Arc::new(RwLock::new(ConnectionMetrics::default())),

				state:Arc::new(RwLock::new(ConnectionState::Disconnected)),
			}
		}

		/// Marks the connection as connected to Spine and logs; no channel is
		/// opened.
		pub async fn Connect(&mut self) -> Result<()> {
			let guard = self.config.read().await;

			let url = guard.mountain_endpoint.clone();

			drop(guard);

			dev_log!("grpc", "Connecting to Spine at: {}", url);

			*self.state.write().await = ConnectionState::Connecting;
			*self.state.write().await = ConnectionState::Connected;
			*self.last_heartbeat.write().await = chrono::Utc::now();
			dev_log!("grpc", "Successfully connected to Spine");

			Ok(())
		}

		/// Disconnect from the Spine service
		pub async fn Disconnect(&mut self) -> Result<()> {
			dev_log!("grpc", "Disconnecting from Spine");

			#[cfg(feature = "grove_echo")]
			{
				self.echo_client = None;
			}

			*self.state.write().await = ConnectionState::Disconnected;
			dev_log!("grpc", "Successfully disconnected from Spine");

			Ok(())
		}

		/// Get the current connection state
		pub async fn GetState(&self) -> ConnectionState {
			*self.state.read().await
		}

		/// Send a request to the Spine service
		///
		/// Returns `Err` when not connected; otherwise records the request in
		/// `ConnectionMetrics` and returns an empty payload.
		///
		/// # Arguments
		///
		/// * `method` - The method name to call
		/// * `_payload` - The request payload (not transmitted)
		pub async fn SendRequest(
			&self,

			method:&str,

			_payload:Vec<u8>,
		) -> Result<Vec<u8>> {
			if self.GetState().await != ConnectionState::Connected {
				return Err(anyhow::anyhow!("Not connected to Spine"));
			}

			dev_log!("grpc", "Sending request: {}", method);

			let mut metrics = self.metrics.write().await;

			metrics.total_requests += 1;

			metrics.successful_requests += 1;

			Ok(Vec::new())
		}

		/// Get the connection metrics
		pub async fn GetMetrics(&self) -> ConnectionMetrics {
			self.metrics.read().await.clone()
		}

		/// Set the heartbeat configuration
		pub fn SetHeartbeatConfig(&mut self, config:HeartbeatConfig) {
			self.heartbeat_config = config;
		}
	}

	#[cfg(feature = "grove_echo")]
	impl SpineConnectionImpl {
		/// Connects the EchoAction client to the configured Mountain endpoint.
		pub async fn ConnectEchoClient(&mut self) -> Result<()> {
			let guard = self.config.read().await;

			let url = guard.mountain_endpoint.clone();

			drop(guard);

			dev_log!("grpc", "Connecting EchoAction client to: {}", url);

			let channel = tonic::transport::Channel::from_shared(url)
				.context("Invalid Mountain URL")?
				.connect()
				.await
				.context("Failed to connect EchoAction client")?;

			self.echo_client = Some(EchoActionServiceClient::new(channel));

			dev_log!("grpc", "EchoAction client connected");

			Ok(())
		}

		/// Sends one EchoAction and returns the response; errors when not
		/// connected, when the client is absent, or when the response reports
		/// failure.
		pub async fn SendEchoAction(
			&self,

			action:EchoAction,
		) -> Result<EchoActionResponse> {
			if self.GetState().await != ConnectionState::Connected {
				return Err(anyhow::anyhow!("Not connected to Spine"));
			}

			let client = self.echo_client.as_ref().ok_or_else(|| {
				anyhow::anyhow!("EchoAction client not connected")
			})?;

			let response = client
				.send_echo_action(action)
				.await
				.context("Failed to send EchoAction")?
				.into_inner();

			if !response.success {
				anyhow::bail!("EchoAction failed: {}", response.error);
			}

			Ok(response)
		}

		/// Wraps an RPC method and payload in an EchoAction and returns the
		/// response payload.
		pub async fn SendRPCViaEcho(
			&self,

			method:&str,

			payload:Vec<u8>,

			metadata:HashMap<String, String>,
		) -> Result<Vec<u8>> {
			let mut headers = metadata;

			headers.insert("rpc_method".to_string(), method.to_string());

			let action = EchoAction {
				action_id:uuid::Uuid::new_v4().to_string(),

				action_type:"rpc".to_string(),

				headers,

				nested_actions:vec![],

				payload,

				source:"grove".to_string(),

				target:"mountain".to_string(),

				timestamp:chrono::Utc::now().timestamp(),
			};

			let response = self.SendEchoAction(action).await?;

			Ok(response.result)
		}

		/// Wraps a named event and payload in an EchoAction and discards the
		/// response payload.
		pub async fn SendEventViaEcho(
			&self,

			event_name:&str,

			payload:Vec<u8>,

			metadata:HashMap<String, String>,
		) -> Result<()> {
			let mut headers = metadata;

			headers.insert("event_name".to_string(), event_name.to_string());

			let action = EchoAction {
				action_id:uuid::Uuid::new_v4().to_string(),

				action_type:"event".to_string(),

				headers,

				nested_actions:vec![],

				payload,

				source:"grove".to_string(),

				target:"mountain".to_string(),

				timestamp:chrono::Utc::now().timestamp(),
			};

			self.SendEchoAction(action).await?;

			Ok(())
		}

		/// Returns whether an EchoAction client has been connected.
		pub fn IsEchoAvailable(&self) -> bool { self.echo_client.is_some() }
	}

	#[cfg(test)]
	mod Test {
		use super::*;

		#[test]
		fn test_connection_state() {
			assert_eq!(ConnectionState::Connected, ConnectionState::Connected);
		}

		#[test]
		fn test_heartbeat_config_default() {
			let config = HeartbeatConfig::default();

			assert_eq!(config.interval_seconds, 30);

			assert!(config.enabled);
		}

		#[tokio::test]
		async fn test_spine_connection_creation() {
			let config = ProtocolConfig {
				mountain_endpoint:"http://127.0.0.1:50051".to_string(),
				..Default::default()
			};

			let connection = SpineConnectionImpl::new(config);

			assert_eq!(
				connection.GetState().await,

				ConnectionState::Disconnected
			);
		}
	}
}

// `SpineConnection` is accessed as `SpineConnection::SpineConnectionImpl`;
// this file re-exports nothing.

/// Protocol version
pub const SpineProtocolVersion:&str = "1.0.0";

/// Default Mountain gRPC endpoint
pub const DefaultMountainEndpoint:&str = "127.0.0.1:50050";

/// Default connection timeout in milliseconds
pub const DefaultConnectionTimeoutMilliseconds:u64 = 5000;

/// Default heartbeat interval in seconds
pub const DefaultHeartbeatIntervalSeconds:u64 = 30;

/// Default message buffer size
pub const DefaultMessageBufferSize:usize = 8192;

/// Protocol configuration
#[derive(Debug, Clone)]
pub struct ProtocolConfig {

	/// Protocol version
	pub version:String,

	/// Mountain endpoint
	pub mountain_endpoint:String,

	/// Connection timeout
	pub connection_timeout_ms:u64,

	/// Heartbeat interval
	pub heartbeat_interval_sec:u64,

	/// Message buffer size
	pub message_buffer_size:usize,

	/// Enable TLS
	pub enable_tls:bool,

	/// Enable compression
	pub enable_compression:bool,
}

impl ProtocolConfig {

	/// Create a new protocol configuration
	pub fn new() -> Self {
		Self {
			connection_timeout_ms:DefaultConnectionTimeoutMilliseconds,

			enable_compression:false,

			enable_tls:false,

			heartbeat_interval_sec:DefaultHeartbeatIntervalSeconds,

			message_buffer_size:DefaultMessageBufferSize,

			mountain_endpoint:DefaultMountainEndpoint.to_string(),

			version:SpineProtocolVersion.to_string(),
		}
	}

	/// Set mountain endpoint
	pub fn WithMountainEndpoint(mut self, endpoint:String) -> Self {
		self.mountain_endpoint = endpoint;

		self
	}

	/// Set connection timeout
	pub fn WithConnectionTimeout(mut self, timeout_ms:u64) -> Self {
		self.connection_timeout_ms = timeout_ms;

		self
	}

	/// Set heartbeat interval
	pub fn WithHeartbeatInterval(mut self, interval_sec:u64) -> Self {
		self.heartbeat_interval_sec = interval_sec;

		self
	}

	/// Enable or disable TLS
	pub fn WithTLS(mut self, enable:bool) -> Self {
		self.enable_tls = enable;

		self
	}

	/// Enable or disable compression
	pub fn WithCompression(mut self, enable:bool) -> Self {
		self.enable_compression = enable;

		self
	}
}

impl Default for ProtocolConfig {

	fn default() -> Self { Self::new() }
}

/// Message types for Spine protocol
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MessageType {

	/// Heartbeat message
	Heartbeat = 0,

	/// Registration message
	Register = 1,

	/// Unregistration message
	Unregister = 2,

	/// Event message
	Event = 3,

	/// Request message
	Request = 4,

	/// Response message
	Response = 5,

	/// Error message
	Error = 6,
}

impl MessageType {

	/// Convert to u32
	pub fn AsU32(self) -> u32 { self as u32 }

	/// Convert from u32
	pub fn FromU32(value:u32) -> Option<Self> {
		match value {
			0 => Some(Self::Heartbeat),

			1 => Some(Self::Register),

			2 => Some(Self::Unregister),

			3 => Some(Self::Event),

			4 => Some(Self::Request),

			5 => Some(Self::Response),

			6 => Some(Self::Error),

			_ => None,
		}
	}
}

/// Protocol error types
#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {

	/// Connection error
	#[error("Connection error: {0}")]
	ConnectionError(String),

	/// Serialization error
	#[error("Serialization error: {0}")]
	SerializationError(String),

	/// Deserialization error
	#[error("Deserialization error: {0}")]
	DeserializationError(String),

	/// Invalid message error
	#[error("Invalid message: {0}")]
	InvalidMessage(String),

	/// Timeout error
	#[error("Timeout error")]
	Timeout,

	/// Protocol error
	#[error("Protocol error: {0}")]
	ProtocolError(String),
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn test_protocol_config_default() {
		let config = ProtocolConfig::default();

		assert_eq!(config.mountain_endpoint, DefaultMountainEndpoint);

		assert_eq!(
			config.connection_timeout_ms,

			DefaultConnectionTimeoutMilliseconds
		);
	}

	#[test]
	fn test_protocol_config_builder() {
		let config = ProtocolConfig::default()
			.WithMountainEndpoint("127.0.0.1:60000".to_string())
			.WithConnectionTimeout(10000)
			.WithHeartbeatInterval(60);

		assert_eq!(config.mountain_endpoint, "127.0.0.1:60000");

		assert_eq!(config.connection_timeout_ms, 10000);

		assert_eq!(config.heartbeat_interval_sec, 60);
	}

	#[test]
	fn test_message_type_conversion() {
		assert_eq!(MessageType::Heartbeat.AsU32(), 0);

		let converted = MessageType::FromU32(0);

		assert_eq!(converted, Some(MessageType::Heartbeat));

		let invalid = MessageType::FromU32(999);

		assert_eq!(invalid, None);
	}
}

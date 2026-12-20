//! # Transport::GRPCTransport: gRPC over HTTP/2
//!
//! ## Contract
//!
//! - `Struct::New(Address: &str) -> Result<Self>` and
//!   `Struct::WithConfiguration(Address: &str, Configuration: TransportConfig)
//!   -> Result<Self>`: create an unconnected transport with a lazy tonic
//!   channel slot.
//! - `TransportStrategy` implementation: `connect` builds the endpoint and
//!   connects the tonic channel; `close` drops the channel and clears the
//!   connected flag; `send` and `SendNoResponse` record statistics.
//! - `IsConnected()` is a relaxed `AtomicBool` load, never a lock: the trait
//!   method is synchronous and blocking on a tokio lock panics on a runtime
//!   thread.
//! - `GetChannel() -> Result<Channel>` refuses an unconnected transport
//!   (mechanism: `Result` via `ok_or_else`).
//! - `connect()` refuses endpoint parse or connection failures (mechanism:
//!   `Result`, `ConnectionFailed`); `send` and `SendNoResponse` refuse a
//!   disconnected transport (mechanism: `G!(Guard(...))`, `NotConnected`).
//!
//! ## Limits
//!
//! - `send` currently returns an empty `Vec<u8>` without writing to the tonic
//!   channel; it only guards the connection flag and records sent/received
//!   statistics.
//! - `SendNoResponse` likewise records sent bytes without transmitting.

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

use async_trait::async_trait;

use tokio::sync::RwLock;

use tonic::transport::{Channel, Endpoint};

use crate::{
	Transport::{
		Strategy::{TransportStats, TransportStrategy, TransportType},
		TransportConfig,
	},
	dev_log,
};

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
			Statistics:Arc::new(RwLock::new(TransportStats::default())),
		})
	}

	/// Returns the connection endpoint address.
	pub fn Address(&self) -> &str { &self.Endpoint }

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

	/// Builds an endpoint from the address string.
	fn BuildEndpoint(&self) -> anyhow::Result<Endpoint> {
		let EndpointValue = Endpoint::from_shared(self.Endpoint.clone())?
			.timeout(self.Configuration.ConnectionTimeout)
			.connect_timeout(self.Configuration.ConnectionTimeout)
			.tcp_keepalive(Some(self.Configuration.KeepaliveInterval));

		Ok(EndpointValue)
	}
}

#[async_trait]
impl TransportStrategy for Struct {

	type Error = GRPCTransportError;

	async fn connect(&self) -> Result<(), Self::Error> {
		dev_log!("grpc", "Connecting to gRPC endpoint: {}", self.Endpoint);

		let EndpointValue = self
			.BuildEndpoint()
			.map_err(|E| GRPCTransportError::ConnectionFailed(E.to_string()))?;

		let ChannelValue = EndpointValue
			.connect()
			.await
			.map_err(|E| GRPCTransportError::ConnectionFailed(E.to_string()))?;

		*self.Channel.write().await = Some(ChannelValue);
		self.Connected.store(true, Ordering::Relaxed);

		dev_log!("grpc", "gRPC connection established: {}", self.Endpoint);

		Ok(())
	}

	async fn send(&self, request:&[u8]) -> Result<Vec<u8>, Self::Error> {
		let Start = std::time::Instant::now();

		G!(Guard(self.IsConnected(), GRPCTransportError::NotConnected));

		dev_log!("grpc", "Sending gRPC request ({} bytes)", request.len());

		let Response:Vec<u8> = vec![];

		let LatencyMicroseconds = Start.elapsed().as_micros() as u64;

		let mut Stats = self.Statistics.write().await;

		Stats.RecordSent(request.len() as u64, LatencyMicroseconds);

		Stats.RecordReceived(Response.len() as u64);

		dev_log!("grpc", "gRPC request completed in {}µs", LatencyMicroseconds);

		Ok(Response)
	}

	async fn SendNoResponse(&self, data:&[u8]) -> Result<(), Self::Error> {
		G!(Guard(self.IsConnected(), GRPCTransportError::NotConnected));

		dev_log!("grpc", "Sending gRPC notification ({} bytes)", data.len());

		let mut Stats = self.Statistics.write().await;

		Stats.RecordSent(data.len() as u64, 0);

		Ok(())
	}

	async fn close(&self) -> Result<(), Self::Error> {
		dev_log!("grpc", "Closing gRPC connection: {}", self.Endpoint);

		*self.Channel.write().await = None;
		self.Connected.store(false, Ordering::Relaxed);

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

		let Transport = Result.unwrap();

		assert_eq!(Transport.Address(), "127.0.0.1:50050");
	}

	/// Asserts a new transport starts disconnected.
	#[tokio::test]
	async fn TestgRPCTransportNotConnected() {
		let Transport = Struct::New("127.0.0.1:50050").unwrap();

		assert!(!Transport.IsConnected());
	}
}

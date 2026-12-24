//! # Transport::Channel::GRPCTransport::TransportStrategy: strategy implementation
//!
//! ## Contract
//!
//! - Implements `TransportStrategy::Trait` for `Struct`: `connect` dials the
//!   endpoint, `send` issues one `ExtensionApiCall` RPC and returns the
//!   correlated reply, `SendNoResponse` performs the same RPC and discards the
//!   reply, `close` drops the channel, `IsConnected` reads the relaxed atomic
//!   and `TransportType` returns `gRPC`.
//!
//! ## Limits
//!
//! - A connection-level failure clears the channel and moves to `Error`.

use super::Struct;

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicU8, Ordering},
};

use async_trait::async_trait;
use tokio::sync::{Mutex, RwLock};
use tonic::transport::{Channel, Endpoint};

#[cfg(not(target_arch = "wasm32"))]
use crate::Transport::Channel::GRPCTransport::Generated::{
	ApiCallRequest,
	ApiCallResponse,
	grove_service_client::GroveServiceClient,
};
use crate::{
	Transport::{
		Strategy::{
			Request::{
				RequestCorrelationId::Fn as RequestCorrelationId,
				RequestMethod::Fn as RequestMethod,
			},
			TransportState::Enum as TransportState,
			TransportStats::Struct as TransportStats,
			TransportStrategy::Trait as TransportStrategy,
			TransportType::Enum as TransportType,
		},
		TransportConfig::Struct as TransportConfig,
	},
	dev_log,
};

use crate::Transport::Channel::GRPCTransport::GRPCTransportError::Enum as GRPCTransportError;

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

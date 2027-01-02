//! # Transport::Channel::gRPCTransport::TransportStrategy: strategy implementation
//!
//! ## Contract
//!
//! - Implements `TransportStrategy::StrategyTransportStrategy` for `Struct`:
//!   `connect` dials the endpoint, `send` issues one `ExtensionAPICall` RPC and
//!   returns the correlated reply, `SendNoResponse` performs the same RPC and
//!   discards the reply, `close` drops the channel, `IsConnected` reads the
//!   relaxed atomic and `TransportType` returns `gRPC`.
//!
//! ## Limits
//!
//! - A connection-level failure clears the channel and moves to `Error`.

#[async_trait]
impl TransportStrategy for ChannelgRPCTransport {
	type Error = gRPCTransportError;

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

				return Err(gRPCTransportError::ConnectionFailed(
					Error.to_string(),
				));
			},
		};

		let ChannelValue = match EndpointValue.connect().await {
			Ok(ChannelValue) => ChannelValue,

			Err(Error) => {
				self.SetState(TransportState::Error);

				return Err(gRPCTransportError::ConnectionFailed(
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

	async fn send(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
		let Clock = Hosted::Time::System_Clock::System_Clock::New();

		let _Operation = self.Operation.lock().await;

		self.EnsureSendable()?;

		self.SetState(TransportState::SendPending);

		dev_log!("grpc", "Sending gRPC request ({} bytes)", request.len());

		match self.SendRequest(request).await {
			Ok(Response) => {
				let LatencyMicroseconds = Clock.Uptime().as_micros() as u64;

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

	async fn SendNoResponse(&self, data: &[u8]) -> Result<(), Self::Error> {
		let Clock = Hosted::Time::System_Clock::System_Clock::New();

		let _Operation = self.Operation.lock().await;

		self.EnsureSendable()?;

		self.SetState(TransportState::SendPending);

		dev_log!("grpc", "Sending gRPC notification ({} bytes)", data.len());

		match self.SendRequest(data).await {
			Ok(_Response) => {
				let LatencyMicroseconds = Clock.Uptime().as_micros() as u64;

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

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicU8, Ordering},
};

use async_trait::async_trait;
use tokio::sync::{Mutex, RwLock};
use tonic::transport::{Channel, Endpoint};

use super::ChannelgRPCTransport;
#[cfg(not(target_arch = "wasm32"))]
use crate::Transport::Channel::gRPCTransport::Generated::{
	ApiCallRequest,
	ApiCallResponse,
	grove_service_client::GroveServiceClient,
};
use crate::{
	Transport::{
		Channel::gRPCTransport::gRPCTransportError::gRPCTransportgRPCTransportError as gRPCTransportError,
		Strategy::{
			Request::{
				RequestCorrelationID::Fn as RequestCorrelationID,
				RequestMethod::Fn as RequestMethod,
			},
			TransportState::StrategyTransportState as TransportState,
			TransportStats::StrategyTransportStats as TransportStats,
			TransportStrategy::StrategyTransportStrategy as TransportStrategy,
			TransportType::StrategyTransportType as TransportType,
		},
		TransportConfig::TransportConfiguration as TransportConfig,
	},
	dev_log,
};

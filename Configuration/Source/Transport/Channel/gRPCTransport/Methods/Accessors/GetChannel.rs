//! # Transport::Channel::gRPCTransport::Methods::Accessors::GetChannel: Returns the active gRPC channel
//!
//! ## Contract
//!
//! - Returns the active gRPC channel.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelgRPCTransport {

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
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicU8, Ordering},
};

use async_trait::async_trait;

use tokio::sync::{Mutex, RwLock};

use tonic::transport::{Channel, Endpoint};

use crate::{
	Transport::{
		Channel::gRPCTransport::{
			ChannelgRPCTransport,
			gRPCTransportError::gRPCTransportgRPCTransportError as gRPCTransportError,
		},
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

#[cfg(not(target_arch = "wasm32"))]
use crate::Transport::Channel::gRPCTransport::Generated::{
	ApiCallRequest,
	ApiCallResponse,
	grove_service_client::GroveServiceClient,
};

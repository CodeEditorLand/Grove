//! # Transport::Channel::gRPCTransport::Methods::Construction::WithConfiguration: Creates a new gRPC transport with custom configuration
//!
//! ## Contract
//!
//! - Creates a new gRPC transport with custom configuration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelgRPCTransport {
	/// Creates a new gRPC transport with custom configuration.
	pub fn WithConfiguration(
		Address: &str,

		Configuration: TransportConfig,
	) -> anyhow::Result<Self> {
		Ok(Self {
			Channel: Arc::new(RwLock::new(None)),
			Configuration,
			Connected: Arc::new(AtomicBool::new(false)),
			Endpoint: Address.to_string(),
			Operation: Arc::new(Mutex::new(())),
			State: Arc::new(AtomicU8::new(
				TransportState::Disconnected.Encode(),
			)),
			Statistics: Arc::new(RwLock::new(TransportStats::default())),
		})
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

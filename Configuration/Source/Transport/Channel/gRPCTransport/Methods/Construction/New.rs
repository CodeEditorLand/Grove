//! # Transport::Channel::gRPCTransport::Methods::Construction::New: Creates a new gRPC transport with the given address
//!
//! ## Contract
//!
//! - Creates a new gRPC transport with the given address.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelgRPCTransport {
	/// Creates a new gRPC transport with the given address.
	pub fn New(Address: &str) -> anyhow::Result<Self> {
		Ok(Self {
			Channel: Arc::new(RwLock::new(None)),
			Configuration: TransportConfig::default(),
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

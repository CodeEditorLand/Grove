//! # Transport::Channel::GRPCTransport::Methods::Construction::WithConfiguration: Creates a new gRPC transport with custom configuration
//!
//! ## Contract
//!
//! - Creates a new gRPC transport with custom configuration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Transport::Channel::GRPCTransport::Struct;

use crate::Transport::Channel::GRPCTransport::GRPCTransportError::Enum as GRPCTransportError;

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

impl Struct {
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
}

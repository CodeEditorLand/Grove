//! # Transport::Channel::GRPCTransport::Methods::State::MarkConnectionLost: Drops the channel and clears the connected flag after a
//!
//! ## Contract
//!
//! - Drops the channel and clears the connected flag after a.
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
	/// Drops the channel and clears the connected flag after a
	/// connection-level failure.
	pub(in crate::Transport::Channel::GRPCTransport) async fn MarkConnectionLost(&self) {
		*self.Channel.write().await = None;

		self.Connected.store(false, Ordering::Relaxed);
	}
}

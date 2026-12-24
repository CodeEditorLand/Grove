//! # Transport::Channel::GRPCTransport::Methods::Accessors::GetChannel: Returns the active gRPC channel
//!
//! ## Contract
//!
//! - Returns the active gRPC channel.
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

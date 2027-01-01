//! # Transport::Channel::gRPCTransport::Methods::State::EnsureSendable: Refuses a send when the transport has no usable channel
//!
//! ## Contract
//!
//! - Refuses a send when the transport has no usable channel.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelgRPCTransport {

	/// Refuses a send when the transport has no usable channel.
	pub(in crate::Transport::Channel::gRPCTransport) fn EnsureSendable(
		&self,
	) -> Result<(), gRPCTransportError> {
		if !self.IsConnected() || !self.State().IsUsable() {
			return Err(gRPCTransportError::NotConnected);
		}

		Ok(())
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

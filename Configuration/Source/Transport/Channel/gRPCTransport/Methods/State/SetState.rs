//! # Transport::Channel::gRPCTransport::Methods::State::SetState: Stores a lifecycle state
//!
//! ## Contract
//!
//! - Stores a lifecycle state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelgRPCTransport {

	/// Stores a lifecycle state.
	pub(in crate::Transport::Channel::gRPCTransport) fn SetState(
		&self,

		State:TransportState,
	) {
		self.State.store(State.Encode(), Ordering::Release);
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

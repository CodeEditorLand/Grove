//! # Transport::Channel::gRPCTransport::Methods::Protocol::BuildEndpoint: Builds an endpoint from the address string
//!
//! ## Contract
//!
//! - Builds an endpoint from the address string.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelgRPCTransport {

	/// Builds an endpoint from the address string.
	///
	/// An address without a URI scheme is treated as plain HTTP so the default
	/// `127.0.0.1:50050` form dials like `http://127.0.0.1:50050`.
	pub(in crate::Transport::Channel::gRPCTransport) fn BuildEndpoint(
		&self,
	) -> anyhow::Result<Endpoint> {
		let Address = if self.Endpoint.contains("://")

			|| self.Endpoint.starts_with("unix:")

		{
			self.Endpoint.clone()
		} else {
			format!("http://{}", self.Endpoint)
		};

		let mut EndpointValue = Endpoint::from_shared(Address)?
			.timeout(self.Configuration.RequestTimeout)
			.connect_timeout(self.Configuration.ConnectionTimeout);

		if self.Configuration.KeepaliveEnabled {
			EndpointValue = EndpointValue
				.tcp_keepalive(Some(self.Configuration.KeepaliveInterval));
		}

		Ok(EndpointValue)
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

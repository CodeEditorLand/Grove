//! # Transport::Channel::GRPCTransport::Methods::Protocol::BuildEndpoint: Builds an endpoint from the address string
//!
//! ## Contract
//!
//! - Builds an endpoint from the address string.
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
	/// Builds an endpoint from the address string.
	///
	/// An address without a URI scheme is treated as plain HTTP so the default
	/// `127.0.0.1:50050` form dials like `http://127.0.0.1:50050`.
	pub(in crate::Transport::Channel::GRPCTransport) fn BuildEndpoint(&self) -> anyhow::Result<Endpoint> {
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

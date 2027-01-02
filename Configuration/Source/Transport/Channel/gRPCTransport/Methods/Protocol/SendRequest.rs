//! # Transport::Channel::gRPCTransport::Methods::Protocol::SendRequest: performs one `ExtensionAPICall` RPC and returns the correlated reply bytes
//!
//! ## Contract
//!
//! - performs one `ExtensionAPICall` RPC and returns the correlated reply
//!   bytes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelgRPCTransport {
	/// Performs one `ExtensionAPICall` RPC and returns the correlated reply
	/// bytes.
	pub(in crate::Transport::Channel::gRPCTransport) async fn SendRequest(
		&self,

		request: &[u8],
	) -> Result<Vec<u8>, gRPCTransportError> {
		#[cfg(not(target_arch = "wasm32"))]
		{
			let mut Client = GroveServiceClient::new(
				self.GetChannel()
					.await
					.map_err(|_| gRPCTransportError::NotConnected)?,
			);

			let CorrelationID = RequestCorrelationID(request);

			let APIMethod = RequestMethod(request);

			let APIRequest = ApiCallRequest {
				arguments: request.to_vec(),

				api_method: APIMethod,

				correlation_id: CorrelationID.clone(),

				extension_id: None,
			};

			let Call = async {
				let Response = Client
					.extension_api_call(tonic::Request::new(APIRequest))
					.await
					.map_err(|Status| {
						if Status.code() == tonic::Code::DeadlineExceeded {
							gRPCTransportError::Timeout
						} else if Status.code() == tonic::Code::Unavailable {
							gRPCTransportError::ConnectionFailed(
								Status.to_string(),
							)
						} else {
							gRPCTransportError::ReceiveFailed(
								Status.to_string(),
							)
						}
					})?;

				Ok::<ApiCallResponse, gRPCTransportError>(Response.into_inner())
			};

			let Response = match tokio::time::timeout(
				self.Configuration.RequestTimeout,
				Call,
			)
			.await
			{
				Ok(Result) => Result?,

				Err(_) => return Err(gRPCTransportError::Timeout),
			};

			if Response.correlation_id != CorrelationID {
				return Err(gRPCTransportError::ReceiveFailed(format!(
					"correlation id mismatch: expected {}, received {}",
					CorrelationID, Response.correlation_id
				)));
			}

			if !Response.success {
				return Err(gRPCTransportError::Error(
					if Response.error_message.is_empty() {
						"remote call reported failure without a message"
							.to_string()
					} else {
						Response.error_message.clone()
					},
				));
			}

			Ok(Response.response_data)
		}

		#[cfg(target_arch = "wasm32")]
		{
			let _ = request;

			Err(gRPCTransportError::Error(
				"gRPC transport is not available on wasm32 targets".to_string(),
			))
		}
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

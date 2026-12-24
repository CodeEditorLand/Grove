//! # Transport::Channel::GRPCTransport::Methods::Protocol::SendRequest: Performs one `ExtensionApiCall` RPC and returns the correlated reply
//!
//! ## Contract
//!
//! - Performs one `ExtensionApiCall` RPC and returns the correlated reply.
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
	/// Performs one `ExtensionApiCall` RPC and returns the correlated reply
	/// bytes.
	pub(in crate::Transport::Channel::GRPCTransport) async fn SendRequest(
		&self,

		request:&[u8],
	) -> Result<Vec<u8>, GRPCTransportError> {
		#[cfg(not(target_arch = "wasm32"))]
		{
			let ChannelValue = self
				.GetChannel()
				.await
				.map_err(|_| GRPCTransportError::NotConnected)?;

			let mut Client = GroveServiceClient::new(ChannelValue);

			let CorrelationId = RequestCorrelationId(request);

			let ApiMethod = RequestMethod(request);

			let ApiRequest = ApiCallRequest {
				arguments:request.to_vec(),

				api_method:ApiMethod,

				correlation_id:CorrelationId.clone(),

				extension_id:None,
			};

			let Call = async {
				let Response = Client
					.extension_api_call(tonic::Request::new(ApiRequest))
					.await
					.map_err(|Status| {
						if Status.code() == tonic::Code::DeadlineExceeded {
							GRPCTransportError::Timeout
						} else if Status.code() == tonic::Code::Unavailable {
							GRPCTransportError::ConnectionFailed(
								Status.to_string(),
							)
						} else {
							GRPCTransportError::ReceiveFailed(
								Status.to_string(),
							)
						}
					})?;

				Ok::<ApiCallResponse, GRPCTransportError>(Response.into_inner())
			};

			let Response = match tokio::time::timeout(
				self.Configuration.RequestTimeout,
				Call,
			)
			.await
			{
				Ok(Result) => Result?,

				Err(_) => return Err(GRPCTransportError::Timeout),
			};

			if Response.correlation_id != CorrelationId {
				return Err(GRPCTransportError::ReceiveFailed(format!(
					"correlation id mismatch: expected {}, received {}",
					CorrelationId, Response.correlation_id
				)));
			}

			if !Response.success {
				let ErrorMessage = if Response.error_message.is_empty() {
					"remote call reported failure without a message".to_string()
				} else {
					Response.error_message.clone()
				};

				return Err(GRPCTransportError::Error(ErrorMessage));
			}

			Ok(Response.response_data)
		}

		#[cfg(target_arch = "wasm32")]
		{
			let _ = request;

			Err(GRPCTransportError::Error(
				"gRPC transport is not available on wasm32 targets".to_string(),
			))
		}
	}
}

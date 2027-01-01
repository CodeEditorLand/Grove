//! # Transport::Channel::gRPCTransport::gRPCTransportError::FromTransportError: transport error conversion
//!
//! ## Contract
//!
//! - `From<tonic::transport::Error>` yields `ConnectionFailed` with the error
//!   text.
//!
//! ## Limits
//!
//! - Maps every tonic transport error to `ConnectionFailed`.

impl From<tonic::transport::Error> for gRPCTransportError {

	fn from(Error:tonic::transport::Error) -> Self {
		gRPCTransportError::ConnectionFailed(Error.to_string())
	}
}

use super::gRPCTransportgRPCTransportError as gRPCTransportError;

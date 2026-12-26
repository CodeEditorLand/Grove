//! # Transport::Channel::GRPCTransport::GRPCTransportError::FromTransportError: transport error conversion
//!
//! ## Contract
//!
//! - `From<tonic::transport::Error>` yields `ConnectionFailed` with the error
//!   text.
//!
//! ## Limits
//!
//! - Maps every tonic transport error to `ConnectionFailed`.

impl From<tonic::transport::Error> for GRPCTransportError {

	fn from(Error:tonic::transport::Error) -> Self {
		GRPCTransportError::ConnectionFailed(Error.to_string())
	}
}

use super::Enum as GRPCTransportError;

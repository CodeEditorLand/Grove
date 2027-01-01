//! # Transport::Channel::gRPCTransport::gRPCTransportError::FromStatus: status conversion
//!
//! ## Contract
//!
//! - `From<tonic::Status>` yields `Error` with the status text.
//!
//! ## Limits
//!
//! - Maps every tonic status to the generic `Error` variant.

impl From<tonic::Status> for gRPCTransportError {

	fn from(Status:tonic::Status) -> Self {
		gRPCTransportError::Error(Status.to_string())
	}
}

use super::gRPCTransportgRPCTransportError as gRPCTransportError;

//! # Transport::Channel::GRPCTransport::GRPCTransportError::FromStatus: status conversion
//!
//! ## Contract
//!
//! - `From<tonic::Status>` yields `Error` with the status text.
//!
//! ## Limits
//!
//! - Maps every tonic status to the generic `Error` variant.

impl From<tonic::Status> for GRPCTransportError {

	fn from(Status:tonic::Status) -> Self {
		GRPCTransportError::Error(Status.to_string())
	}
}

use super::Enum as GRPCTransportError;

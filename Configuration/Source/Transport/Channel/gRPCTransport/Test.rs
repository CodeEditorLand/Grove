//! # Transport::Channel::gRPCTransport::Test: gRPC transport tests
//!
//! ## Contract
//!
//! - Covers transport creation address retention and the initial disconnected
//!   state.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here dials a gRPC endpoint.

#[cfg(test)]
mod Test {
	/// Asserts a new transport keeps the address it was constructed with.
	#[test]
	fn TestgRPCTransportCreation() {
		let Result = ChannelgRPCTransport::New("127.0.0.1:50050");

		assert!(Result.is_ok());

		assert_eq!(Result.unwrap().Address(), "127.0.0.1:50050");
	}

	/// Asserts a new transport starts disconnected.
	#[tokio::test]
	async fn TestgRPCTransportNotConnected() {
		assert!(
			!ChannelgRPCTransport::New("127.0.0.1:50050")
				.unwrap()
				.IsConnected()
		);
	}

	use crate::Transport::{
		Channel::gRPCTransport::ChannelgRPCTransport,
		Strategy::TransportStrategy::StrategyTransportStrategy as TransportStrategy,
	};
}

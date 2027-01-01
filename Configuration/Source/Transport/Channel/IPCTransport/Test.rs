//! # Transport::Channel::IPCTransport::Test: IPC transport tests
//!
//! ## Contract
//!
//! - Covers transport creation, custom socket path retention and the initial
//!   disconnected state.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here dials a peer or exchanges frames.

#[cfg(test)]
mod Test {
	/// Asserts a new IPC transport can be created on Unix and Windows.
	#[test]
	fn TestIPCTransportCreation() {
		#[cfg(any(unix, windows))]
		{
			assert!(IPCTransport::New().is_ok());
		}
	}

	/// Asserts a custom Unix socket path is retained and reported.
	#[cfg(unix)]
	#[test]
	fn TestIPCTransportWithSocketPath() {
		let Result = IPCTransport::WithSocketPath(Path::new("/tmp/test.sock"));

		assert!(Result.is_ok());

		assert_eq!(
			Result.unwrap().GetSocketPath(),

			Some(Path::new("/tmp/test.sock"))
		);
	}

	/// Asserts a new IPC transport starts disconnected.
	#[tokio::test]
	async fn TestIPCTransportNotConnected() {
		#[cfg(any(unix, windows))]
		{
			assert!(!IPCTransport::New().unwrap().IsConnected());
		}
	}

	use std::path::Path;

	use crate::Transport::{
		Channel::IPCTransport::ChannelIPCTransport as IPCTransport,
		Strategy::TransportStrategy::StrategyTransportStrategy as TransportStrategy,
	};
}

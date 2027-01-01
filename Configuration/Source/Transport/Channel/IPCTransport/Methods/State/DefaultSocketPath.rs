//! # Transport::Channel::IPCTransport::Methods::State::DefaultSocketPath: Returns the default socket path for the current platform
//!
//! ## Contract
//!
//! - Returns the default socket path for the current platform.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelIPCTransport {

	/// Returns the default socket path for the current platform.
	#[cfg(unix)]
	pub(in crate::Transport::Channel::IPCTransport) fn DefaultSocketPath()

	-> PathBuf {
		let mut Path = std::env::temp_dir();

		Path.push("grove-ipc.sock");

		Path
	}
}

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicBool, AtomicU8, Ordering},
	},
	time::Duration,
};

use async_trait::async_trait;

use bytes::Bytes;

use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	sync::{Mutex, RwLock},
};

use crate::{
	Transport::{
		Channel::IPCTransport::ChannelIPCTransport,
		Strategy::{
			Request::RequestCorrelationID::Fn as RequestCorrelationID,
			TransportMessage::StrategyTransportMessage as TransportMessage,
			TransportState::StrategyTransportState as TransportState,
			TransportStats::StrategyTransportStats as TransportStats,
			TransportStrategy::StrategyTransportStrategy as TransportStrategy,
			TransportType::StrategyTransportType as TransportType,
		},
		TransportConfig::TransportConfiguration as TransportConfig,
	},
	dev_log,
};

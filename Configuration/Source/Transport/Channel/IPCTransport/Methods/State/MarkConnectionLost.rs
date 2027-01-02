//! # Transport::Channel::IPCTransport::Methods::State::MarkConnectionLost: drops the stream and clears the connected flag after a socket, framing or correlation failure
//!
//! ## Contract
//!
//! - drops the stream and clears the connected flag after a socket, framing
//!   or correlation failure.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelIPCTransport {
	/// Drops the stream and clears the connected flag after a socket, framing
	/// or correlation failure.
	pub(in crate::Transport::Channel::IPCTransport) async fn MarkConnectionLost(
		&self,
	) {
		*self.Connection.lock().await = None;

		self.Connected.store(false, Ordering::Relaxed);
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

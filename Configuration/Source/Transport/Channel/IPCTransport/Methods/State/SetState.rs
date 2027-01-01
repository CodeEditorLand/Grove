//! # Transport::Channel::IPCTransport::Methods::State::SetState: Stores a lifecycle state
//!
//! ## Contract
//!
//! - Stores a lifecycle state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelIPCTransport {

	/// Stores a lifecycle state.
	pub(in crate::Transport::Channel::IPCTransport) fn SetState(
		&self,

		State:TransportState,
	) {
		self.State.store(State.Encode(), Ordering::Release);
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

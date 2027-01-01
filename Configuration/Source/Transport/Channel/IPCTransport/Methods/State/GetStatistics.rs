//! # Transport::Channel::IPCTransport::Methods::State::GetStatistics: Returns a snapshot of transport statistics
//!
//! ## Contract
//!
//! - Returns a snapshot of transport statistics.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelIPCTransport {

	/// Returns a snapshot of transport statistics.
	pub async fn GetStatistics(&self) -> TransportStats {
		self.Statistics.read().await.clone()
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

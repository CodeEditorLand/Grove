//! # Transport::Channel::IPCTransport::Methods::State::GetStatistics: Returns a snapshot of transport statistics
//!
//! ## Contract
//!
//! - Returns a snapshot of transport statistics.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Returns a snapshot of transport statistics.
	pub async fn GetStatistics(&self) -> TransportStats {
		self.Statistics.read().await.clone()
	}
}

use crate::Transport::Channel::IPCTransport::Struct;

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
		Strategy::{
			Request::RequestCorrelationId::Fn as RequestCorrelationId,
			TransportMessage::Struct as TransportMessage,
			TransportState::Enum as TransportState,
			TransportStats::Struct as TransportStats,
			TransportStrategy::Trait as TransportStrategy,
			TransportType::Enum as TransportType,
		},
		TransportConfig::Struct as TransportConfig,
	},
	dev_log,
};

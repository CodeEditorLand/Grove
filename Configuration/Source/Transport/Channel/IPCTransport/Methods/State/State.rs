//! # Transport::Channel::IPCTransport::Methods::State::State: Returns the current transport lifecycle state
//!
//! ## Contract
//!
//! - Returns the current transport lifecycle state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

impl Struct {
	/// Returns the current transport lifecycle state.
	pub fn State(&self) -> TransportState {
		TransportState::Decode(self.State.load(Ordering::Acquire))
	}
}

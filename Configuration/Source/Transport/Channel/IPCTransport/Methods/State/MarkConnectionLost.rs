//! # Transport::Channel::IPCTransport::Methods::State::MarkConnectionLost: Drops the stream and clears the connected flag after a socket, framing
//!
//! ## Contract
//!
//! - Drops the stream and clears the connected flag after a socket, framing.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Drops the stream and clears the connected flag after a socket, framing
	/// or correlation failure.
	pub(in crate::Transport::Channel::IPCTransport) async fn MarkConnectionLost(&self) {
		*self.Connection.lock().await = None;

		self.Connected.store(false, Ordering::Relaxed);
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

//! # Transport::Channel::IPCTransport::Methods::State::DefaultSocketPath: Returns the default socket path for the current platform
//!
//! ## Contract
//!
//! - Returns the default socket path for the current platform.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Returns the default socket path for the current platform.
	#[cfg(unix)]
	pub(in crate::Transport::Channel::IPCTransport) fn DefaultSocketPath() -> PathBuf {
		let mut Path = std::env::temp_dir();

		Path.push("grove-ipc.sock");

		Path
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

//! # Transport::Channel::IPCTransport::Methods::State::GetSocketPath: Returns the socket path (Unix only)
//!
//! ## Contract
//!
//! - Returns the socket path (Unix only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Returns the socket path (Unix only).
	#[cfg(unix)]
	pub fn GetSocketPath(&self) -> Option<&Path> { self.SocketPath.as_deref() }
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

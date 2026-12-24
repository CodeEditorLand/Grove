//! # Transport::Channel::IPCTransport::Methods::Construction::New: Creates a new IPC transport using the platform default socket path or
//!
//! ## Contract
//!
//! - Creates a new IPC transport using the platform default socket path or.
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
	/// Creates a new IPC transport using the platform default socket path or
	/// pipe name.
	pub fn New() -> anyhow::Result<Self> {
		#[cfg(unix)]
		{
			let SocketPath = Self::DefaultSocketPath();

			Ok(Self {
				Configuration:TransportConfig::default(),
				Connected:Arc::new(AtomicBool::new(false)),
				Connection:Arc::new(Mutex::new(None)),
				Operation:Arc::new(Mutex::new(())),
				PipeName:None,
				SocketPath:Some(SocketPath),
				State:Arc::new(AtomicU8::new(
					TransportState::Disconnected.Encode(),
				)),
				Statistics:Arc::new(RwLock::new(TransportStats::default())),
			})
		}

		#[cfg(windows)]
		{
			Ok(Self {
				Configuration:TransportConfig::default(),
				Connected:Arc::new(AtomicBool::new(false)),
				Connection:Arc::new(Mutex::new(None)),
				Operation:Arc::new(Mutex::new(())),
				PipeName:Some(r"\\.\pipe\grove-ipc".to_string()),
				SocketPath:None,
				State:Arc::new(AtomicU8::new(
					TransportState::Disconnected.Encode(),
				)),
				Statistics:Arc::new(RwLock::new(TransportStats::default())),
			})
		}

		#[cfg(not(any(unix, windows)))]
		{
			Err(anyhow::anyhow!("IPC transport not supported on this platform"))
		}
	}
}

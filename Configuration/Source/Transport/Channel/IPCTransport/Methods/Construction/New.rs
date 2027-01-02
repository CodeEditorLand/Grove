//! # Transport::Channel::IPCTransport::Methods::Construction::New: creates a new IPC transport using the platform default socket path or pipe name
//!
//! ## Contract
//!
//! - creates a new IPC transport using the platform default socket path or
//!   pipe name.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelIPCTransport {
	/// Creates a new IPC transport using the platform default socket path or
	/// pipe name.
	pub fn New() -> anyhow::Result<Self> {
		#[cfg(unix)]
		{
			let SocketPath = Self::DefaultSocketPath();

			Ok(Self {
				Configuration: TransportConfig::default(),
				Connected: Arc::new(AtomicBool::new(false)),
				Connection: Arc::new(Mutex::new(None)),
				Operation: Arc::new(Mutex::new(())),
				PipeName: None,
				SocketPath: Some(SocketPath),
				State: Arc::new(AtomicU8::new(
					TransportState::Disconnected.Encode(),
				)),
				Statistics: Arc::new(RwLock::new(TransportStats::default())),
			})
		}

		#[cfg(windows)]
		{
			Ok(Self {
				Configuration: TransportConfig::default(),
				Connected: Arc::new(AtomicBool::new(false)),
				Connection: Arc::new(Mutex::new(None)),
				Operation: Arc::new(Mutex::new(())),
				PipeName: Some(r"\\.\pipe\grove-ipc".to_string()),
				SocketPath: None,
				State: Arc::new(AtomicU8::new(
					TransportState::Disconnected.Encode(),
				)),
				Statistics: Arc::new(RwLock::new(TransportStats::default())),
			})
		}

		#[cfg(not(any(unix, windows)))]
		{
			Err(anyhow::anyhow!("IPC transport not supported on this platform"))
		}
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

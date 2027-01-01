//! # Transport::Channel::IPCTransport::Methods::Construction::WithSocketPath: Creates a new IPC transport with a custom Unix domain socket path
//!
//! ## Contract
//!
//! - Creates a new IPC transport with a custom Unix domain socket path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelIPCTransport {
	/// Creates a new IPC transport with a custom Unix domain socket path.
	pub fn WithSocketPath<P: AsRef<Path>>(
		SocketPath: P,
	) -> anyhow::Result<Self> {
		#[cfg(unix)]
		{
			Ok(Self {
				Configuration: TransportConfig::default(),
				Connected: Arc::new(AtomicBool::new(false)),
				Connection: Arc::new(Mutex::new(None)),
				Operation: Arc::new(Mutex::new(())),
				PipeName: None,
				SocketPath: Some(SocketPath.as_ref().to_path_buf()),
				State: Arc::new(AtomicU8::new(
					TransportState::Disconnected.Encode(),
				)),
				Statistics: Arc::new(RwLock::new(TransportStats::default())),
			})
		}

		#[cfg(not(unix))]
		{
			Err(anyhow::anyhow!("Unix sockets not supported on this platform"))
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

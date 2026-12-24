//! # Transport::Channel::IPCTransport::Methods::State::EnsureSendable: Refuses a send when the transport has no usable connection
//!
//! ## Contract
//!
//! - Refuses a send when the transport has no usable connection.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Transport::Channel::IPCTransport::Struct;

use crate::Transport::Channel::IPCTransport::Contract::IPCTransportError::Enum as IPCTransportError;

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
	/// Refuses a send when the transport has no usable connection.
	pub(in crate::Transport::Channel::IPCTransport) fn EnsureSendable(&self) -> Result<(), IPCTransportError> {
		if !self.IsConnected() || !self.State().IsUsable() {
			return Err(IPCTransportError::NotConnected);
		}

		Ok(())
	}
}

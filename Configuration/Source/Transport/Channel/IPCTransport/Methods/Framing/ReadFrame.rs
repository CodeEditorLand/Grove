//! # Transport::Channel::IPCTransport::Methods::Framing::ReadFrame: Reads one 4-byte big-endian length header and its frame body
//!
//! ## Contract
//!
//! - Reads one 4-byte big-endian length header and its frame body.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Reads one 4-byte big-endian length header and its frame body.
#[cfg(any(unix, windows))]
pub(in crate::Transport::Channel::IPCTransport) async fn Fn(
	Connection:&mut IPCConnection,
) -> Result<Vec<u8>, IPCTransportError> {
	let mut Header = [0u8; 4];

	Connection.read_exact(&mut Header).await.map_err(|Error| {
		IPCTransportError::ReceiveFailed(format!(
			"failed to read frame header: {}",
			Error
		))
	})?;

	let Length = u32::from_be_bytes(Header) as usize;

	if Length > MaximumFrameBytes {
		return Err(IPCTransportError::ReceiveFailed(format!(
			"frame of {} bytes exceeds maximum {}",
			Length, MaximumFrameBytes
		)));
	}

	let mut Body = vec![0u8; Length];

	Connection.read_exact(&mut Body).await.map_err(|Error| {
		IPCTransportError::ReceiveFailed(format!(
			"failed to read frame body: {}",
			Error
		))
	})?;

	Ok(Body)
}

use crate::Transport::Channel::IPCTransport::Struct;

use crate::Transport::Channel::IPCTransport::Contract::IPCTransportError::Enum as IPCTransportError;
use crate::Transport::Channel::IPCTransport::Contract::IPCConnection::Type as IPCConnection;
use crate::Transport::Channel::IPCTransport::Contract::MaximumFrameBytes::Const as MaximumFrameBytes;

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

//! # Transport::Channel::IPCTransport::Methods::Framing::WriteFrame: Writes a 4-byte big-endian length header followed by the frame body
//!
//! ## Contract
//!
//! - Writes a 4-byte big-endian length header followed by the frame body.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

/// Writes a 4-byte big-endian length header followed by the frame body.
#[cfg(any(unix, windows))]
pub(in crate::Transport::Channel::IPCTransport) async fn Fn(
	Connection:&mut IPCConnection,

	Payload:&[u8],
) -> Result<(), IPCTransportError> {
	if Payload.len() > MaximumFrameBytes {
		return Err(IPCTransportError::SendFailed(format!(
			"frame of {} bytes exceeds maximum {}",
			Payload.len(),
			MaximumFrameBytes
		)));
	}

	let Length = u32::try_from(Payload.len()).map_err(|_| {
		IPCTransportError::SendFailed("frame length exceeds u32".to_string())
	})?;

	let Header = Length.to_be_bytes();

	Connection.write_all(&Header).await.map_err(|Error| {
		IPCTransportError::SendFailed(format!(
			"failed to write frame header: {}",
			Error
		))
	})?;

	Connection.write_all(Payload).await.map_err(|Error| {
		IPCTransportError::SendFailed(format!(
			"failed to write frame body: {}",
			Error
		))
	})?;

	Connection.flush().await.map_err(|Error| {
		IPCTransportError::SendFailed(format!(
			"failed to flush frame: {}",
			Error
		))
	})?;

	Ok(())
}

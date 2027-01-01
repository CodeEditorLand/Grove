//! # Transport::Channel::IPCTransport::Methods::Framing::WriteFrame: Writes a 4-byte big-endian length header followed by the frame body
//!
//! ## Contract
//!
//! - Writes a 4-byte big-endian length header followed by the frame body.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

	Connection
		.write_all(
			&u32::try_from(Payload.len())
				.map_err(|_| {
					IPCTransportError::SendFailed(
						"frame length exceeds u32".to_string(),
					)
				})?
				.to_be_bytes(),
		)
		.await
		.map_err(|Error| {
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
		Channel::IPCTransport::{
			Contract::{
				IPCConnection::ContractIPCConnectionTypeType as IPCConnection,
				IPCTransportError::ContractIPCTransportError as IPCTransportError,
				MaximumFrameBytes::Const as MaximumFrameBytes,
			},
			ChannelIPCTransport,
		},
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

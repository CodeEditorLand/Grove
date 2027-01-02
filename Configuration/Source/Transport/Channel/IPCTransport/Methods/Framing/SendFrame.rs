//! # Transport::Channel::IPCTransport::Methods::Framing::SendFrame: writes one request frame and returns the payload of the correlated reply frame
//!
//! ## Contract
//!
//! - writes one request frame and returns the payload of the correlated reply
//!   frame.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ChannelIPCTransport {
	/// Writes one request frame and returns the payload of the correlated
	/// reply frame.
	#[cfg(any(unix, windows))]
	pub(in crate::Transport::Channel::IPCTransport) async fn SendFrame(
		&self,

		Request: &[u8],
	) -> Result<Vec<u8>, IPCTransportError> {
		let CorrelationID = RequestCorrelationID(Request);

		let Envelope = BuildEnvelope("request", Request, &CorrelationID)?;

		let Exchange = async {
			let mut ConnectionGuard = self.Connection.lock().await;

			let Connection = ConnectionGuard
				.as_mut()
				.ok_or(IPCTransportError::NotConnected)?;

			WriteFrame(Connection, &Envelope).await?;

			Ok::<Vec<u8>, IPCTransportError>(ReadFrame(Connection).await?)
		};

		let Body = match tokio::time::timeout(
			self.Configuration.RequestTimeout,
			Exchange,
		)
		.await
		{
			Ok(Result) => Result?,

			Err(_) => return Err(IPCTransportError::Timeout),
		};

		let Response = TransportMessage::FromBytes(&Body).map_err(|Error| {
			IPCTransportError::ReceiveFailed(format!(
				"invalid IPC response envelope: {}",
				Error
			))
		})?;

		if Response.message_id != CorrelationID {
			return Err(IPCTransportError::ReceiveFailed(format!(
				"correlation id mismatch: expected {}, received {}",
				CorrelationID, Response.message_id
			)));
		}

		Ok(Response.payload.to_vec())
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
		Channel::IPCTransport::{
			ChannelIPCTransport,
			Contract::{
				IPCConnection::ContractIPCConnectionTypeType as IPCConnection,
				IPCTransportError::ContractIPCTransportError as IPCTransportError,
			},
			Methods::Framing::{
				BuildEnvelope::Fn as BuildEnvelope,
				ReadFrame::Fn as ReadFrame,
				WriteFrame::Fn as WriteFrame,
			},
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

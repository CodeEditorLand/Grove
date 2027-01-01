//! # Transport::Channel::IPCTransport::Methods::Framing::BuildEnvelope: Builds a length-prefixed JSON `TransportMessage` envelope
//!
//! ## Contract
//!
//! - Builds a length-prefixed JSON `TransportMessage` envelope.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Builds a length-prefixed JSON `TransportMessage` envelope.
#[cfg(any(unix, windows))]
pub(in crate::Transport::Channel::IPCTransport) fn Fn(
	MessageType: &str,

	Payload: &[u8],

	CorrelationID: &str,
) -> Result<Vec<u8>, IPCTransportError> {
	let mut Message =
		TransportMessage::new(MessageType, Bytes::copy_from_slice(Payload));

	Message.message_id = CorrelationID.to_string();

	Message
		.ToBytes()
		.map(|Encoded| Encoded.to_vec())
		.map_err(|Error| IPCTransportError::SendFailed(Error.to_string()))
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
			Contract::IPCTransportError::ContractIPCTransportError as IPCTransportError,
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

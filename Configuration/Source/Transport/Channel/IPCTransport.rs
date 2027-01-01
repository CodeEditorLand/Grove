//! # Transport::Channel::IPCTransport: local process communication
//!
//! ## Contract
//!
//! - `Methods::Construction::New() -> Result<Self>`: on Unix records the
//!   default `grove-ipc.sock` path in the temp directory; on Windows records
//!   the `\\.\pipe\grove-ipc` pipe name; refuses other platforms (mechanism:
//!   `Result`).
//! - `Methods::Construction::WithSocketPath(SocketPath: P) -> Result<Self>`:
//!   records a custom Unix socket path; refuses non-Unix platforms (mechanism:
//!   `Result`).
//! - Wire format: each frame is a 4-byte big-endian length followed by a JSON
//!   `TransportMessage` envelope. A request uses `message_type = "request"`,
//!   `message_id` as the correlation id, and the raw request bytes in
//!   `payload`; the peer must reply with a `TransportMessage` carrying the same
//!   `message_id` and the reply bytes in `payload`. A notification uses
//!   `message_type = "notification"` and expects no reply.
//! - `TransportStrategy` implementation: `connect` dials the existing Unix
//!   socket or Windows named pipe and stores the stream; `close` drops the
//!   stream without deleting the peer's socket file; `send` writes one request
//!   frame and returns the payload of the correlated reply frame;
//!   `SendNoResponse` writes one notification frame.
//! - Lifecycle: `Disconnected -> Connecting -> Connected -> SendPending ->
//!   Reply/Error -> Closed`. Any socket, framing, timeout or correlation error
//!   drops the stream and moves to `Error`, so the next call refuses with
//!   `NotConnected` until `connect` is called again.
//! - `IsConnected()` is a relaxed `AtomicBool` load, never a lock;
//!   `Methods::State::State() -> TransportState` reports the lifecycle state.
//! - Refuses a disconnected transport (`NotConnected`), a dial failure
//!   (`ConnectionFailed`), a connect or request timeout (`Timeout`), a write
//!   failure (`SendFailed`), and a read, frame-size, envelope or correlation
//!   failure (`ReceiveFailed`); a frame larger than 64 MiB is refused before
//!   its body is read (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The peer must speak the length-prefixed `TransportMessage` envelope
//!   described above; there is no negotiation or version handshake.
//! - `send` serialises requests through one operation lock, so at most one
//!   request is in flight on a transport at a time.
//! - `MaximumRetries`, `RetryDelay` and `KeepaliveEnabled` are not used.
//! - On platforms that are neither Unix nor Windows, `connect` refuses with
//!   `NotSupported` and `send`/`SendNoResponse` do the same.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Contract`: `IPCConnection`, `IPCTransportError`, `MaximumFrameBytes`.
//! - `Methods`: `Construction`, `Framing`, `State`.
//! - `TransportStrategy`: the trait impl.
//! - `Test`: the transport tests.

pub mod Contract;

pub mod Debug;

pub mod Methods;

pub mod TransportStrategy;

#[cfg(test)]
mod Test;

/// IPC transport for local process communication.
#[derive(Clone)]
pub struct ChannelIPCTransport {
	/// Unix domain socket path (macOS/Linux).
	pub(in crate::Transport::Channel::IPCTransport) SocketPath: Option<PathBuf>,

	/// Named pipe identifier (Windows).
	pub(in crate::Transport::Channel::IPCTransport) PipeName: Option<String>,

	/// Transport configuration.
	pub(in crate::Transport::Channel::IPCTransport) Configuration:
		TransportConfig,

	/// Whether the transport is currently connected.
	///
	/// A plain flag, not a `RwLock`: `TransportStrategy::IsConnected` is a
	/// synchronous trait method, so a lock here could only be read by blocking
	/// on it - which panics when the caller is a runtime thread (`send` and
	/// `SendNoResponse` are async). An atomic removes the lock, the panic,
	/// and the false `NotConnected` that a non-blocking `try_read` would
	/// report under contention.
	pub(in crate::Transport::Channel::IPCTransport) Connected: Arc<AtomicBool>,

	/// Lifecycle state, stored as a `TransportState` byte.
	pub(in crate::Transport::Channel::IPCTransport) State: Arc<AtomicU8>,

	/// Open stream, or `None` before `connect` and after `close` or a failure.
	pub(in crate::Transport::Channel::IPCTransport) Connection:
		Arc<Mutex<Option<IPCConnection>>>,

	/// Serialises connect, send and close so state transitions and stream
	/// replacement cannot interleave.
	pub(in crate::Transport::Channel::IPCTransport) Operation: Arc<Mutex<()>>,

	/// Transport statistics.
	pub(in crate::Transport::Channel::IPCTransport) Statistics:
		Arc<RwLock<TransportStats>>,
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

use crate::Transport::{
	Channel::IPCTransport::Contract::{
		IPCConnection::ContractIPCConnectionTypeType as IPCConnection,
		IPCTransportError::ContractIPCTransportError as IPCTransportError,
	},
	Strategy::TransportStats::StrategyTransportStats as TransportStats,
	TransportConfig::TransportConfiguration as TransportConfig,
};

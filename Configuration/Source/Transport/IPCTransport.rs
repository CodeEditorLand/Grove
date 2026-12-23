//! # Transport::IPCTransport: local process communication
//!
//! ## Contract
//!
//! - `IPCTransport::New() -> Result<Self>`: on Unix records the default
//!   `grove-ipc.sock` path in the temp directory; on Windows records the
//!   `\\.\pipe\grove-ipc` pipe name; refuses other platforms (mechanism:
//!   `Result`).
//! - `IPCTransport::WithSocketPath(SocketPath: P) -> Result<Self>`: records a
//!   custom Unix socket path; refuses non-Unix platforms (mechanism: `Result`).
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
//! - `IsConnected()` is a relaxed `AtomicBool` load, never a lock; `State() ->
//!   TransportState` reports the lifecycle state.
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
			RequestCorrelationId,
			TransportMessage,
			TransportState,
			TransportStats,
			TransportStrategy,
			TransportType,
		},
		TransportConfig,
	},
	dev_log,
};

/// Platform connection type: a Unix domain socket or a Windows named pipe.
#[cfg(unix)]
type IPCConnection = tokio::net::UnixStream;

/// Platform connection type: a Unix domain socket or a Windows named pipe.
#[cfg(windows)]
type IPCConnection = tokio::net::windows::named_pipe::NamedPipeClient;

/// Placeholder connection type for unsupported platforms.
#[cfg(not(any(unix, windows)))]
type IPCConnection = ();

/// Largest IPC frame body accepted, in bytes (64 MiB).
const MaximumFrameBytes:usize = 64 * 1024 * 1024;

/// IPC transport for local process communication.
#[derive(Clone)]
pub struct IPCTransport {
	/// Unix domain socket path (macOS/Linux).
	SocketPath:Option<PathBuf>,

	/// Named pipe identifier (Windows).
	PipeName:Option<String>,

	/// Transport configuration.
	Configuration:TransportConfig,

	/// Whether the transport is currently connected.
	///
	/// A plain flag, not a `RwLock`: `TransportStrategy::IsConnected` is a
	/// synchronous trait method, so a lock here could only be read by blocking
	/// on it - which panics when the caller is a runtime thread (`send` and
	/// `SendNoResponse` are async). An atomic removes the lock, the panic,
	/// and the false `NotConnected` that a non-blocking `try_read` would
	/// report under contention.
	Connected:Arc<AtomicBool>,

	/// Lifecycle state, stored as a `TransportState` byte.
	State:Arc<AtomicU8>,

	/// Open stream, or `None` before `connect` and after `close` or a failure.
	Connection:Arc<Mutex<Option<IPCConnection>>>,

	/// Serialises connect, send and close so state transitions and stream
	/// replacement cannot interleave.
	Operation:Arc<Mutex<()>>,

	/// Transport statistics.
	Statistics:Arc<RwLock<TransportStats>>,
}

impl std::fmt::Debug for IPCTransport {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("IPCTransport")
			.field("SocketPath", &self.SocketPath)
			.field("PipeName", &self.PipeName)
			.field("Connected", &self.IsConnected())
			.field("State", &self.State())
			.finish()
	}
}

impl IPCTransport {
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

	/// Creates a new IPC transport with a custom Unix domain socket path.
	pub fn WithSocketPath<P:AsRef<Path>>(SocketPath:P) -> anyhow::Result<Self> {
		#[cfg(unix)]
		{
			Ok(Self {
				Configuration:TransportConfig::default(),
				Connected:Arc::new(AtomicBool::new(false)),
				Connection:Arc::new(Mutex::new(None)),
				Operation:Arc::new(Mutex::new(())),
				PipeName:None,
				SocketPath:Some(SocketPath.as_ref().to_path_buf()),
				State:Arc::new(AtomicU8::new(
					TransportState::Disconnected.Encode(),
				)),
				Statistics:Arc::new(RwLock::new(TransportStats::default())),
			})
		}

		#[cfg(not(unix))]
		{
			Err(anyhow::anyhow!("Unix sockets not supported on this platform"))
		}
	}

	/// Returns the default socket path for the current platform.
	#[cfg(unix)]
	fn DefaultSocketPath() -> PathBuf {
		let mut Path = std::env::temp_dir();

		Path.push("grove-ipc.sock");

		Path
	}

	/// Returns the socket path (Unix only).
	#[cfg(unix)]
	pub fn GetSocketPath(&self) -> Option<&Path> { self.SocketPath.as_deref() }

	/// Returns a snapshot of transport statistics.
	pub async fn GetStatistics(&self) -> TransportStats {
		self.Statistics.read().await.clone()
	}

	/// Returns the current transport lifecycle state.
	pub fn State(&self) -> TransportState {
		TransportState::Decode(self.State.load(Ordering::Acquire))
	}

	/// Stores a lifecycle state.
	fn SetState(&self, State:TransportState) {
		self.State.store(State.Encode(), Ordering::Release);
	}

	/// Refuses a send when the transport has no usable connection.
	fn EnsureSendable(&self) -> Result<(), IPCTransportError> {
		if !self.IsConnected() || !self.State().IsUsable() {
			return Err(IPCTransportError::NotConnected);
		}

		Ok(())
	}

	/// Drops the stream and clears the connected flag after a socket, framing
	/// or correlation failure.
	async fn MarkConnectionLost(&self) {
		*self.Connection.lock().await = None;

		self.Connected.store(false, Ordering::Relaxed);
	}

	/// Writes one request frame and returns the payload of the correlated
	/// reply frame.
	#[cfg(any(unix, windows))]
	async fn SendFrame(
		&self,

		Request:&[u8],
	) -> Result<Vec<u8>, IPCTransportError> {
		let CorrelationId = RequestCorrelationId(Request);

		let Envelope = BuildEnvelope("request", Request, &CorrelationId)?;

		let Exchange = async {
			let mut ConnectionGuard = self.Connection.lock().await;

			let Connection = ConnectionGuard
				.as_mut()
				.ok_or(IPCTransportError::NotConnected)?;

			WriteFrame(Connection, &Envelope).await?;

			let Body = ReadFrame(Connection).await?;

			Ok::<Vec<u8>, IPCTransportError>(Body)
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

		if Response.message_id != CorrelationId {
			return Err(IPCTransportError::ReceiveFailed(format!(
				"correlation id mismatch: expected {}, received {}",
				CorrelationId, Response.message_id
			)));
		}

		Ok(Response.payload.to_vec())
	}
}

/// Builds a length-prefixed JSON `TransportMessage` envelope.
#[cfg(any(unix, windows))]
fn BuildEnvelope(
	MessageType:&str,

	Payload:&[u8],

	CorrelationId:&str,
) -> Result<Vec<u8>, IPCTransportError> {
	let mut Message =
		TransportMessage::new(MessageType, Bytes::copy_from_slice(Payload));

	Message.message_id = CorrelationId.to_string();

	Message
		.ToBytes()
		.map(|Encoded| Encoded.to_vec())
		.map_err(|Error| IPCTransportError::SendFailed(Error.to_string()))
}

/// Writes a 4-byte big-endian length header followed by the frame body.
#[cfg(any(unix, windows))]
async fn WriteFrame(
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

/// Reads one 4-byte big-endian length header and its frame body.
#[cfg(any(unix, windows))]
async fn ReadFrame(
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

#[async_trait]
impl TransportStrategy for IPCTransport {
	type Error = IPCTransportError;

	async fn connect(&self) -> Result<(), Self::Error> {
		let _Operation = self.Operation.lock().await;

		dev_log!("transport", "Connecting to IPC transport");

		self.SetState(TransportState::Connecting);

		self.Connected.store(false, Ordering::Relaxed);

		*self.Connection.lock().await = None;

		#[cfg(unix)]
		{
			let SocketPath = match &self.SocketPath {
				Some(SocketPath) => SocketPath.clone(),

				None => {
					self.SetState(TransportState::Error);

					return Err(IPCTransportError::ConnectionFailed(
						"no Unix socket path configured".to_string(),
					));
				},
			};

			let Stream = match tokio::time::timeout(
				self.Configuration.ConnectionTimeout,
				tokio::net::UnixStream::connect(&SocketPath),
			)
			.await
			{
				Ok(Ok(Stream)) => Stream,

				Ok(Err(Error)) => {
					self.SetState(TransportState::Error);

					return Err(IPCTransportError::ConnectionFailed(format!(
						"failed to connect to socket {:?}: {}",
						SocketPath, Error
					)));
				},

				Err(_) => {
					self.SetState(TransportState::Error);

					return Err(IPCTransportError::Timeout);
				},
			};

			*self.Connection.lock().await = Some(Stream);
			self.Connected.store(true, Ordering::Relaxed);

			self.SetState(TransportState::Connected);

			dev_log!(
				"transport",
				"IPC connection established: {:?}",
				SocketPath
			);
		}

		#[cfg(windows)]
		{
			let PipeName = match &self.PipeName {
				Some(PipeName) => PipeName.clone(),

				None => {
					self.SetState(TransportState::Error);

					return Err(IPCTransportError::ConnectionFailed(
						"no named pipe configured".to_string(),
					));
				},
			};

			let Deadline = std::time::Instant::now()
				+ self.Configuration.ConnectionTimeout;

			loop {
				match tokio::net::windows::named_pipe::ClientOptions::new()
					.open(PipeName.as_str())
				{
					Ok(Client) => {
						*self.Connection.lock().await = Some(Client);
						self.Connected.store(true, Ordering::Relaxed);

						self.SetState(TransportState::Connected);

						dev_log!(
							"transport",
							"IPC connection established: {}",
							PipeName
						);

						break;
					},

					Err(Error) => {
						// ERROR_FILE_NOT_FOUND (2): the server has not created
						// its pipe instance yet. ERROR_PIPE_BUSY (231): every
						// instance is serving another client. Both are retried
						// until the connection timeout.
						let Retryable =
							matches!(Error.raw_os_error(), Some(2) | Some(231));

						if Retryable {
							if std::time::Instant::now() < Deadline {
								tokio::time::sleep(Duration::from_millis(50))
									.await;

								continue;
							}

							self.SetState(TransportState::Error);

							return Err(IPCTransportError::Timeout);
						}

						self.SetState(TransportState::Error);

						return Err(IPCTransportError::ConnectionFailed(
							format!(
								"failed to open named pipe {}: {}",
								PipeName, Error
							),
						));
					},
				}
			}
		}

		#[cfg(not(any(unix, windows)))]
		{
			self.SetState(TransportState::Error);

			return Err(IPCTransportError::NotSupported);
		}

		Ok(())
	}

	async fn send(&self, request:&[u8]) -> Result<Vec<u8>, Self::Error> {
		#[cfg(any(unix, windows))]
		{
			let Start = std::time::Instant::now();

			let _Operation = self.Operation.lock().await;

			self.EnsureSendable()?;

			self.SetState(TransportState::SendPending);

			dev_log!(
				"transport",
				"Sending IPC request ({} bytes)",
				request.len()
			);

			match self.SendFrame(request).await {
				Ok(Response) => {
					let LatencyMicroseconds =
						Start.elapsed().as_micros() as u64;

					let mut Stats = self.Statistics.write().await;

					Stats.RecordSent(request.len() as u64, LatencyMicroseconds);

					Stats.RecordReceived(Response.len() as u64);

					drop(Stats);

					self.SetState(TransportState::Reply);

					Ok(Response)
				},

				Err(Error) => {
					self.MarkConnectionLost().await;

					let mut Stats = self.Statistics.write().await;

					Stats.RecordError();

					drop(Stats);

					self.SetState(TransportState::Error);

					dev_log!("transport", "IPC request failed: {}", Error);

					Err(Error)
				},
			}
		}

		#[cfg(not(any(unix, windows)))]
		{
			let _ = request;

			Err(IPCTransportError::NotSupported)
		}
	}

	async fn SendNoResponse(&self, data:&[u8]) -> Result<(), Self::Error> {
		#[cfg(any(unix, windows))]
		{
			let Start = std::time::Instant::now();

			let _Operation = self.Operation.lock().await;

			self.EnsureSendable()?;

			self.SetState(TransportState::SendPending);

			dev_log!(
				"transport",
				"Sending IPC notification ({} bytes)",
				data.len()
			);

			let CorrelationId = RequestCorrelationId(data);

			let Envelope =
				match BuildEnvelope("notification", data, &CorrelationId) {
					Ok(Envelope) => Envelope,

					Err(Error) => {
						self.MarkConnectionLost().await;

						self.Statistics.write().await.RecordError();

						self.SetState(TransportState::Error);

						return Err(Error);
					},
				};

			let Write = async {
				let mut ConnectionGuard = self.Connection.lock().await;

				let Connection = ConnectionGuard
					.as_mut()
					.ok_or(IPCTransportError::NotConnected)?;

				WriteFrame(Connection, &Envelope).await
			};

			match tokio::time::timeout(self.Configuration.RequestTimeout, Write)
				.await
			{
				Ok(Ok(())) => {
					let LatencyMicroseconds =
						Start.elapsed().as_micros() as u64;

					self.Statistics
						.write()
						.await
						.RecordSent(data.len() as u64, LatencyMicroseconds);

					self.SetState(TransportState::Reply);

					Ok(())
				},

				Ok(Err(Error)) => {
					self.MarkConnectionLost().await;

					self.Statistics.write().await.RecordError();

					self.SetState(TransportState::Error);

					Err(Error)
				},

				Err(_) => {
					self.MarkConnectionLost().await;

					self.Statistics.write().await.RecordError();

					self.SetState(TransportState::Error);

					Err(IPCTransportError::Timeout)
				},
			}
		}

		#[cfg(not(any(unix, windows)))]
		{
			let _ = data;

			Err(IPCTransportError::NotSupported)
		}
	}

	async fn close(&self) -> Result<(), Self::Error> {
		let _Operation = self.Operation.lock().await;

		dev_log!("transport", "Closing IPC connection");

		*self.Connection.lock().await = None;
		self.Connected.store(false, Ordering::Relaxed);

		self.SetState(TransportState::Closed);

		dev_log!("transport", "IPC connection closed");

		Ok(())
	}

	fn IsConnected(&self) -> bool { self.Connected.load(Ordering::Relaxed) }

	fn TransportType(&self) -> TransportType { TransportType::IPC }
}

/// IPC transport error variants.
#[derive(Debug, thiserror::Error)]
pub enum IPCTransportError {
	/// Failed to establish IPC connection
	#[error("Connection failed: {0}")]
	ConnectionFailed(String),

	/// Failed to send message via IPC
	#[error("Send failed: {0}")]
	SendFailed(String),

	/// Failed to receive message via IPC
	#[error("Receive failed: {0}")]
	ReceiveFailed(String),

	/// Transport is not connected
	#[error("Not connected")]
	NotConnected,

	/// IPC not supported on this platform
	#[error("IPC not supported on this platform")]
	NotSupported,

	/// Failed to clean up IPC resources
	#[error("Cleanup failed: {0}")]
	CleanupFailed(String),

	/// Socket communication error
	#[error("Socket error: {0}")]
	SocketError(String),

	/// Operation timed out
	#[error("Timeout")]
	Timeout,
}

#[cfg(test)]
mod Test {
	use super::*;

	/// Asserts a new IPC transport can be created on Unix and Windows.
	#[test]
	fn TestIPCTransportCreation() {
		#[cfg(any(unix, windows))]
		{
			assert!(IPCTransport::New().is_ok());
		}
	}

	/// Asserts a custom Unix socket path is retained and reported.
	#[cfg(unix)]
	#[test]
	fn TestIPCTransportWithSocketPath() {
		let Result = IPCTransport::WithSocketPath(Path::new("/tmp/test.sock"));

		assert!(Result.is_ok());

		assert_eq!(
			Result.unwrap().GetSocketPath(),
			Some(Path::new("/tmp/test.sock"))
		);
	}

	/// Asserts a new IPC transport starts disconnected.
	#[tokio::test]
	async fn TestIPCTransportNotConnected() {
		#[cfg(any(unix, windows))]
		{
			assert!(!IPCTransport::New().unwrap().IsConnected());
		}
	}
}

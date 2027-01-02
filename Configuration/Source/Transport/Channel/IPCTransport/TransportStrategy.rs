//! # Transport::Channel::IPCTransport::TransportStrategy: strategy implementation
//!
//! ## Contract
//!
//! - Implements `TransportStrategy::StrategyTransportStrategy` for `Struct`:
//!   `connect` dials the existing socket/pipe, `send` writes one request frame
//!   and returns the correlated reply payload, `SendNoResponse` writes one
//!   notification frame, `close` drops the stream, `IsConnected` reads the
//!   relaxed atomic and `TransportType` returns `IPC`.
//!
//! ## Limits
//!
//! - Any socket, framing, timeout or correlation error drops the stream and
//!   moves to `Error`.

#[async_trait]
impl TransportStrategy for ChannelIPCTransport {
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

			let Clock = Hosted::Time::System_Clock::System_Clock::New();

			let Deadline =
				Clock.Uptime() + self.Configuration.ConnectionTimeout;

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
							if Clock.Uptime() < Deadline {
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

	async fn send(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error> {
		#[cfg(any(unix, windows))]
		{
			let Clock = Hosted::Time::System_Clock::System_Clock::New();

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
					let LatencyMicroseconds = Clock.Uptime().as_micros() as u64;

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

	async fn SendNoResponse(&self, data: &[u8]) -> Result<(), Self::Error> {
		#[cfg(any(unix, windows))]
		{
			let Clock = Hosted::Time::System_Clock::System_Clock::New();

			let _Operation = self.Operation.lock().await;

			self.EnsureSendable()?;

			self.SetState(TransportState::SendPending);

			dev_log!(
				"transport",
				"Sending IPC notification ({} bytes)",
				data.len()
			);

			let CorrelationID = RequestCorrelationID(data);

			let Envelope =
				match BuildEnvelope("notification", data, &CorrelationID) {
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

				WriteFrame(
					ConnectionGuard
						.as_mut()
						.ok_or(IPCTransportError::NotConnected)?,
					&Envelope,
				)
				.await
			};

			match tokio::time::timeout(self.Configuration.RequestTimeout, Write)
				.await
			{
				Ok(Ok(())) => {
					let LatencyMicroseconds = Clock.Uptime().as_micros() as u64;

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

use super::ChannelIPCTransport;
use crate::{
	Transport::{
		Channel::IPCTransport::{
			Contract::{
				IPCConnection::ContractIPCConnectionTypeType as IPCConnection,
				IPCTransportError::ContractIPCTransportError as IPCTransportError,
			},
			Methods::Framing::{
				BuildEnvelope::Fn as BuildEnvelope,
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

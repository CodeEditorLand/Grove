//! # Transport::Channel::MistTransport: JSON-RPC over Mist's WebSocket
//!
//! ## Contract
//!
//! - Feature-gated on `websocket`; re-exports `MistTransport` from the inline
//!   `websocket` module.
//! - `TransportStrategy` implementation: `connect` dials `Address`; `send`
//!   parses a JSON `{ "method", "params" }` object and returns the serialized
//!   reply; `SendNoResponse` sends a notification; `close` clears the client.
//! - `MUST` attach the shared secret from `MountainWebSocketSecret` when the
//!   variable is set and parses as hex; otherwise dial without a secret.
//! - `MUST` reconnect with the shared Common Mist base schedule
//!   (`Common::Transport::Policy::Limit::Mist::ReconnectBase`, 5 attempts:
//!   100/200/400/1000/2000 ms) on a dropped connection and retry the invoke or
//!   notify once.
//! - Refuses a payload that is not valid JSON when `serde_json::from_slice`
//!   fails (mechanism: `Result`, `JSON` variant); a missing or non-string
//!   `method` falls back to the empty string and a missing `params` to null.
//! - Refuses `send` or `SendNoResponse` before `connect` or after `close`
//!   (mechanism: `Result`, `NotConnected`).
//!
//! ## Limits
//!
//! - Without the `websocket` feature the module is empty.
//! - `IsConnected` uses a non-blocking `try_lock` and reports `false` while the
//!   client lock is held.

#[cfg(feature = "websocket")]
/// Feature-gated Mist WebSocket transport and its error type.
#[cfg(feature = "websocket")]
pub mod websocket {
	/// Grove transport backed by the Mist WebSocket server running on
	/// Mountain. Connects to `ws://127.0.0.1:<port>` with the shared secret
	/// established at Mountain boot time.
	pub struct MistTransport {
		/// WebSocket endpoint address, for example `ws://127.0.0.1:5051`.
		Address: String,

		/// Stored client, or `None` before `connect` and after `close`.
		Client:
			Arc<Mutex<Option<Arc<Mist::WebSocket::Client::WebSocketClient>>>>,
	}

	impl std::fmt::Debug for MistTransport {
		fn fmt(
			&self,

			Formatter: &mut std::fmt::Formatter<'_>,
		) -> std::fmt::Result {
			Formatter
				.debug_struct("MistTransport")
				.field("Address", &self.Address)
				.field("Connected", &self.IsConnected())
				.finish()
		}
	}

	impl MistTransport {
		/// Creates a new `MistTransport` targeting `address`
		/// (e.g. `"ws://127.0.0.1:5051"`).
		pub fn New(Address: impl Into<String>) -> Self {
			Self { Address: Address.into(), Client: Arc::new(Mutex::new(None)) }
		}

		/// Returns the stored client if connected, else `None`.
		async fn GetClient(
			&self,
		) -> Option<Arc<Mist::WebSocket::Client::WebSocketClient>> {
			self.Client.lock().await.clone()
		}

		/// Opens a fresh Mist client to `Address`, attaching the
		/// per-spawn shared secret from `MountainWebSocketSecret`
		/// (inherited from Mountain's environment) when present.
		async fn Dial(
			&self,
		) -> anyhow::Result<Arc<Mist::WebSocket::Client::WebSocketClient>>
		{
			match Hosted::Environment::Read::String("MountainWebSocketSecret")
				.and_then(|Hex| {
					Mist::WebSocket::Secret::WebSocketSecret::FromHex(&Hex).ok()
				}) {
				Some(Secret) => {
					Mist::WebSocket::Client::WebSocketClient::ConnectWithSecret(
						&self.Address,
						&Secret,
					)
					.await
				},

				None => {
					Mist::WebSocket::Client::WebSocketClient::Connect(
						&self.Address,
					)
					.await
				},
			}
		}

		/// Reconnects with the shared Common Mist base schedule (100/200/400/1000/2000
		/// ms, 5 attempts), storing and returning the fresh client. Propagates
		/// the last connect error once the attempts are exhausted.
		async fn Reconnect(
			&self,
		) -> Result<
			Arc<Mist::WebSocket::Client::WebSocketClient>,
			MistTransportError,
		> {
			let mut LastError: Option<anyhow::Error> = None;

			for Delay in ReconnectBase::Const {
				tokio::time::sleep(std::time::Duration::from_millis(Delay))
					.await;

				match self.Dial().await {
					Ok(Client) => {
						*self.Client.lock().await = Some(Client.clone());

						return Ok(Client);
					},

					Err(Error) => LastError = Some(Error),
				}
			}

			Err(MistTransportError::ConnectionFailed(LastError.unwrap_or_else(
				|| anyhow::anyhow!("reconnect attempts exhausted"),
			)))
		}

		/// Returns the live client, transparently reconnecting when the
		/// stored one has dropped its connection. A `None` slot means
		/// `connect()` was never called (or `close()` was) - that stays
		/// a hard `NotConnected` error rather than an implicit dial.
		async fn LiveClient(
			&self,
		) -> Result<
			Arc<Mist::WebSocket::Client::WebSocketClient>,
			MistTransportError,
		> {
			let Client = self
				.GetClient()
				.await
				.ok_or(MistTransportError::NotConnected)?;

			if Client.IsClosed() { self.Reconnect().await } else { Ok(Client) }
		}
	}

	/// Returns `true` when a Mist invoke/notify error string indicates a
	/// dropped connection (as opposed to a server-side handler error).
	fn IsDisconnect(Error: &str) -> bool {
		Error.contains("connection closed")
			|| Error.contains("send failed")
			|| Error.contains("request cancelled")
	}

	/// Transport error type for MistTransport.
	#[derive(Debug, thiserror::Error)]
	pub enum MistTransportError {
		/// No client is stored: `connect` was never called or `close` ran.
		#[error("not connected")]
		NotConnected,

		/// Dialing the WebSocket endpoint failed.
		#[error("connection failed: {0}")]
		ConnectionFailed(anyhow::Error),

		/// The server returned a handler error for an invoke or notify.
		#[error("request failed: {0}")]
		RequestFailed(String),

		/// The request or response was not valid JSON.
		#[error("json error: {0}")]
		JSON(#[from] serde_json::Error),
	}

	#[async_trait]
	impl TransportStrategy for MistTransport {
		type Error = MistTransportError;

		async fn connect(&self) -> Result<(), Self::Error> {
			let Client = self
				.Dial()
				.await
				.map_err(MistTransportError::ConnectionFailed)?;

			*self.Client.lock().await = Some(Client);

			Ok(())
		}

		async fn send(&self, Request: &[u8]) -> Result<Vec<u8>, Self::Error> {
			let Message: serde_json::Value = serde_json::from_slice(Request)?;

			let Method =
				G!(Message |> Key("method") |> Texted |> Or("") |> Genic);

			let Params = G!(Message |> Key("params") |> Clone |> Null);

			let Client = self.LiveClient().await?;

			let Result = match Client.invoke(&Method, Params.clone()).await {
				Ok(Result) => Result,

				Err(Error) if IsDisconnect(&Error) => {
					let Fresh = self.Reconnect().await?;

					Fresh
						.invoke(&Method, Params)
						.await
						.map_err(MistTransportError::RequestFailed)?
				},

				Err(Error) => {
					return Err(MistTransportError::RequestFailed(Error));
				},
			};

			Ok(serde_json::to_vec(&Result)?)
		}

		async fn SendNoResponse(&self, Data: &[u8]) -> Result<(), Self::Error> {
			let Message: serde_json::Value = serde_json::from_slice(Data)?;

			let Method =
				G!(Message |> Key("method") |> Texted |> Or("") |> Genic);

			let Params = G!(Message |> Key("params") |> Clone |> Null);

			let Client = self.LiveClient().await?;

			match Client.notify(&Method, Params.clone()).await {
				Ok(()) => Ok(()),

				Err(Error) if IsDisconnect(&Error) => {
					self.Reconnect()
						.await?
						.notify(&Method, Params)
						.await
						.map_err(MistTransportError::RequestFailed)
				},

				Err(Error) => Err(MistTransportError::RequestFailed(Error)),
			}
		}

		async fn close(&self) -> Result<(), Self::Error> {
			*self.Client.lock().await = None;

			Ok(())
		}

		fn IsConnected(&self) -> bool {
			self.Client
				.try_lock()
				.ok()
				.and_then(|G| G.as_ref().map(|C| !C.IsClosed()))
				.unwrap_or(false)
		}

		fn TransportType(&self) -> TransportType { TransportType::WebSocket }
	}

	use std::sync::Arc;

	use async_trait::async_trait;
	use tokio::sync::Mutex;

	use Common::Transport::Policy::Limit::Mist::ReconnectBase;

	use crate::Transport::Strategy::{
		TransportStrategy::StrategyTransportStrategy as TransportStrategy,
		TransportType::StrategyTransportType as TransportType,
	};
}

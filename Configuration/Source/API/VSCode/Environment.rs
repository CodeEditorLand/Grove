//! # VSCode::Environment: the `vscode.env` surface
//!
//! ## Contract
//!
//! - `GetEnvVar(<Name>) -> Option<String>`: returns the process environment
//!   value, or `None` when unset or not valid Unicode.
//! - `IsWindows()`, `IsMac()`, `IsLinux() -> bool`: report the target the
//!   binary was compiled for via `cfg!`.
//! - `AppName() -> String`: returns `VSCODE_APP_NAME`, else `"VS Code"`.
//! - `AppRoot() -> Option<String>`: returns `VSCODE_APP_ROOT` when set.
//! - `AppHost() -> String`: returns `VSCODE_APP_HOST`, else `"desktop"`.
//! - `Language() -> String`: returns `VSCODE_LANGUAGE`, else `LANG`/`LC_ALL`
//!   without its locale suffix, else `"en"`.
//! - `MachineId() -> String` / `SessionId() -> String`: return
//!   `VSCODE_MACHINE_ID` / `VSCODE_SESSION_ID` when set; otherwise the machine
//!   id is a stable 16-hex-digit digest (`"grove-<16 hex>"`) of the lowercased
//!   `COMPUTERNAME`/`HOSTNAME` (or of `"machine"` when neither is set) and the
//!   session id is a fresh per-facade UUID (`"grove-<uuid>"`). The hostname is
//!   never returned in clear text.
//! - `RemoteName() -> Option<String>`: returns `VSCODE_REMOTE_NAME` when set.
//! - `Shell() -> String`: returns `SHELL` (Unix) or `COMSPEC` (Windows), else
//!   `"sh"`.
//! - `UiKind() -> String`: returns `VSCODE_UI_KIND`, else `"desktop"`.
//! - `UriScheme() -> String`: returns `VSCODE_URI_SCHEME`, else `"vscode"`.
//! - `LogLevel() -> String`: returns `VSCODE_LOG_LEVEL`, else `"info"`.
//! - `IsNewAppInstall()`, `IsTelemetryEnabled()`, `IsPortable()`, `IsWeb()` and
//!   `IsMobile() -> bool`: environment-derived capability flags (`true` only
//!   for telemetry by default).
//! - `NewWithTransport(<Transport>) -> Self`: builds the namespace with a
//!   Mountain transport so the host round-trips below are live; `new()` leaves
//!   it unwired.
//! - `ClipboardReadText() -> Result<Option<String>, String>`: round-trips
//!   `nativeHost:readClipboardText`; `None` without a transport.
//! - `ClipboardWriteText(<Text>) -> Result<(), String>`: round-trips
//!   `nativeHost:writeClipboardText`; refuses without a transport.
//! - `OpenExternal(<Uri>) -> Result<bool, String>`: round-trips
//!   `nativeHost:openExternal` and reports whether the host accepted the open;
//!   `false` without a transport.
//! - `AsExternalUri(<Uri>) -> Result<String, String>`: round-trips
//!   `env:asExternalUri` and returns the resolved URI; without a transport the
//!   URI is returned unchanged (the local no-op VS Code specifies).
//!
//! ## Limits
//!
//! - Reports the compile-time target, not the runtime platform.
//! - The machine digest uses `DefaultHasher`, not a cryptographic hash, and is
//!   stable only for one Rust release: it is a privacy-preserving stable id,
//!   not a security token. `VSCODE_MACHINE_ID` overrides it verbatim.
//! - Does not validate or normalise environment values; `AppName` reads
//!   `VSCODE_APP_NAME` (else `"VS Code"`), not the configuration service.
//! - Clipboard and external-URI calls depend entirely on the wired transport;
//!   without one, read/open report absence rather than touching the local
//!   system clipboard or shell.
//! - `AsExternalUri` parses only the common string/object reply shapes; an
//!   object reply must carry `uri` or `scheme`/`authority`/`path` fields.

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport, dev_log};

/// Environment namespace
#[derive(Debug, Clone)]
pub struct Environment {
	/// Optional transport to Mountain for host UI round-trips.
	transport:Option<Arc<Transport>>,

	/// Session id generated for this facade when `VSCODE_SESSION_ID` is unset.
	session_id:String,
}

impl Environment {
	/// Create a new Environment instance
	pub fn new() -> Self {
		Self {
			session_id:format!("grove-{}", uuid::Uuid::new_v4()),

			transport:None,
		}
	}

	/// Create an Environment wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			session_id:format!("grove-{}", uuid::Uuid::new_v4()),

			transport:Some(transport),
		}
	}

	/// Send one request over the transport and parse its JSON reply.
	async fn Request(
		&self,

		method:&str,

		parameters:serde_json::Value,
	) -> Result<Option<serde_json::Value>, String> {
		let Some(Transport) = &self.transport else {
			return Ok(None);
		};

		let Message =
			serde_json::json!({ "method": method, "parameters": parameters });

		let Bytes = serde_json::to_vec(&Message)
			.map_err(|e| format!("{} serialise: {}", method, e))?;

		let Response = Transport
			.send(&Bytes)
			.await
			.map_err(|e| format!("{} send: {}", method, e))?;

		let Value:serde_json::Value = serde_json::from_slice(&Response)
			.map_err(|e| format!("{} parse: {}", method, e))?;

		if Value.is_null() { Ok(None) } else { Ok(Some(Value)) }
	}

	/// Read the system clipboard as text.
	pub async fn ClipboardReadText(&self) -> Result<Option<String>, String> {
		match self
			.Request("nativeHost:readClipboardText", serde_json::json!({}))
			.await?
		{
			Some(serde_json::Value::String(Text)) => Ok(Some(Text)),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("text")
					.or_else(|| Object.get("value"))
					.and_then(serde_json::Value::as_str)
					.map(String::from))
			},

			_ => Ok(None),
		}
	}

	/// Alias for [`Self::ClipboardReadText`].
	pub async fn ReadClipboardText(&self) -> Result<Option<String>, String> {
		self.ClipboardReadText().await
	}

	/// Write text to the system clipboard.
	pub async fn ClipboardWriteText(&self, text:String) -> Result<(), String> {
		if self.transport.is_none() {
			return Err("nativeHost:writeClipboardText requires a transport"
				.to_string());
		}

		self.Request(
			"nativeHost:writeClipboardText",
			// Mountain's `ClipboardText::Write` reads argument 0 as a string,
			// so the text itself is the parameter value.
			serde_json::json!(text),
		)
		.await?;

		Ok(())
	}

	/// Alias for [`Self::ClipboardWriteText`].
	pub async fn WriteClipboardText(&self, text:String) -> Result<(), String> {
		self.ClipboardWriteText(text).await
	}

	/// Open a URI with the host's default application.
	pub async fn OpenExternal(&self, uri:String) -> Result<bool, String> {
		match self
			.Request(
				"nativeHost:openExternal",
				serde_json::json!({ "url": uri }),
			)
			.await?
		{
			Some(serde_json::Value::Bool(Opened)) => Ok(Opened),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("success")
					.or_else(|| Object.get("opened"))
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(false))
			},

			_ => Ok(false),
		}
	}

	/// Resolve a URI to a form that is accessible externally.
	pub async fn AsExternalUri(&self, uri:String) -> Result<String, String> {
		match self
			.Request(
				"env:asExternalUri",
				// Mountain's `env:asExternalUri` handler reads argument 0 as
				// a URI string.
				serde_json::json!(uri.clone()),
			)
			.await?
		{
			Some(serde_json::Value::String(Resolved)) => Ok(Resolved),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("uri")
					.and_then(serde_json::Value::as_str)
					.map(String::from)
					.unwrap_or_else(|| {
						let Scheme = Object
							.get("scheme")
							.and_then(serde_json::Value::as_str)
							.unwrap_or("file");

						let Authority = Object
							.get("authority")
							.and_then(serde_json::Value::as_str)
							.unwrap_or("");

						let Path = Object
							.get("path")
							.and_then(serde_json::Value::as_str)
							.unwrap_or("/");

						let Query = Object
							.get("query")
							.and_then(serde_json::Value::as_str)
							.unwrap_or("");

						let Fragment = Object
							.get("fragment")
							.and_then(serde_json::Value::as_str)
							.unwrap_or("");

						let mut Resolved =
							format!("{}://{}{}", Scheme, Authority, Path);

						if !Query.is_empty() {
							Resolved.push('?');

							Resolved.push_str(Query);
						}

						if !Fragment.is_empty() {
							Resolved.push('#');

							Resolved.push_str(Fragment);
						}

						Resolved
					}))
			},

			_ => Ok(uri),
		}
	}

	/// Get an environment variable; `None` when unset or not valid Unicode.
	pub fn GetEnvVar(&self, name:String) -> Option<String> {
		std::env::var(name).ok()
	}

	/// Check if running on a specific platform (compile-time target).
	pub fn IsWindows(&self) -> bool { cfg!(windows) }

	/// Check if running on macOS (compile-time target).
	pub fn IsMac(&self) -> bool { cfg!(target_os = "macos") }

	/// Check if running on Linux (compile-time target).
	pub fn IsLinux(&self) -> bool { cfg!(target_os = "linux") }

	/// Get the app name from `VSCODE_APP_NAME`; defaults to `"VS Code"`.
	pub fn AppName(&self) -> String {
		std::env::var("VSCODE_APP_NAME")
			.unwrap_or_else(|_| "VS Code".to_string())
	}

	/// Get the app root from `VSCODE_APP_ROOT`; `None` when unset.
	pub fn AppRoot(&self) -> Option<String> {
		std::env::var("VSCODE_APP_ROOT").ok()
	}

	/// Get the application host kind (`desktop`, `web` or `cli`).
	pub fn AppHost(&self) -> String {
		std::env::var("VSCODE_APP_HOST")
			.unwrap_or_else(|_| "desktop".to_string())
	}

	/// Get the display language identifier.
	pub fn Language(&self) -> String {
		if let Ok(Language) = std::env::var("VSCODE_LANGUAGE") {
			if !Language.is_empty() {
				return Language;
			}
		}

		for Name in ["LANG", "LC_ALL", "LC_MESSAGES"] {
			if let Ok(Value) = std::env::var(Name) {
				let Base = Value
					.split('.')
					.next()
					.unwrap_or("")
					.split('@')
					.next()
					.unwrap_or("")
					.replace('_', "-");

				if !Base.is_empty()
					&& Base.as_str() != "C"
					&& Base.as_str() != "POSIX"
				{
					return Base;
				}
			}
		}

		"en".to_string()
	}

	/// Get the machine identifier as a stable digest of the host name.
	///
	/// Mirrors Mountain's `Environment::GetMachineID`: the host name is
	/// hashed with `DefaultHasher` so the identifier is stable across calls
	/// and processes without exposing the machine name in clear text. An
	/// explicit `VSCODE_MACHINE_ID` wins verbatim.
	pub fn MachineId(&self) -> String {
		use std::{
			collections::hash_map::DefaultHasher,
			hash::{Hash, Hasher},
		};

		std::env::var("VSCODE_MACHINE_ID").unwrap_or_else(|_| {
			let Host = std::env::var("COMPUTERNAME")
				.or_else(|_| std::env::var("HOSTNAME"))
				.unwrap_or_default();

			let Seed = match Host.is_empty() {
				true => "machine".to_string(),

				false => Host.to_lowercase(),
			};

			let mut Hasher = DefaultHasher::new();

			Seed.hash(&mut Hasher);

			format!("grove-{:016x}", Hasher.finish())
		})
	}

	/// Get the current session identifier.
	pub fn SessionId(&self) -> String {
		std::env::var("VSCODE_SESSION_ID")
			.unwrap_or_else(|_| self.session_id.clone())
	}

	/// Get the remote authority name, if any.
	pub fn RemoteName(&self) -> Option<String> {
		std::env::var("VSCODE_REMOTE_NAME").ok()
	}

	/// Get the default shell path.
	pub fn Shell(&self) -> String {
		let Name = if cfg!(windows) { "COMSPEC" } else { "SHELL" };

		std::env::var(Name).unwrap_or_else(|_| "sh".to_string())
	}

	/// Get the UI kind (`desktop` or `web`).
	pub fn UiKind(&self) -> String {
		std::env::var("VSCODE_UI_KIND")
			.unwrap_or_else(|_| "desktop".to_string())
	}

	/// Get the URI scheme used for this host.
	pub fn UriScheme(&self) -> String {
		std::env::var("VSCODE_URI_SCHEME")
			.unwrap_or_else(|_| "vscode".to_string())
	}

	/// Get the current log level.
	pub fn LogLevel(&self) -> String {
		std::env::var("VSCODE_LOG_LEVEL").unwrap_or_else(|_| "info".to_string())
	}

	/// Whether this is a fresh install.
	pub fn IsNewAppInstall(&self) -> bool {
		std::env::var("VSCODE_NEW_INSTALL")
			.map(|Value| Value == "1" || Value.eq_ignore_ascii_case("true"))
			.unwrap_or(false)
	}

	/// Whether telemetry is enabled.
	pub fn IsTelemetryEnabled(&self) -> bool {
		std::env::var("VSCODE_TELEMETRY_ENABLED")
			.map(|Value| Value != "0" && !Value.eq_ignore_ascii_case("false"))
			.unwrap_or(true)
	}

	/// Whether the application is portable.
	pub fn IsPortable(&self) -> bool {
		std::env::var("VSCODE_PORTABLE")
			.map(|Value| Value == "1" || Value.eq_ignore_ascii_case("true"))
			.unwrap_or(false)
	}

	/// Whether this host runs in a browser.
	pub fn IsWeb(&self) -> bool { self.UiKind() == "web" }

	/// Whether this host runs on a mobile device.
	pub fn IsMobile(&self) -> bool {
		std::env::var("VSCODE_IS_MOBILE")
			.map(|Value| Value == "1" || Value.eq_ignore_ascii_case("true"))
			.unwrap_or(false)
	}
}

impl Default for Environment {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn EnvironmentReportsDesktopDefaults() {
		let Env = Environment::new();

		assert_eq!(Env.AppName(), "VS Code");

		assert_eq!(Env.UriScheme(), "vscode");

		assert!(!Env.Language().is_empty());
	}
}

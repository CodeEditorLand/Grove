//! # VSCode::ExtensionSurface::Environment: the `vscode.env` surface
//!
//! ## Contract
//!
//! - `Methods::Platform::GetEnvVar(<Name>) -> Option<String>`: returns the
//!   process environment value, or `None` when unset or not valid Unicode.
//! - `Methods::Platform::{IsWindows, IsMac, IsLinux} -> bool`: report the
//!   target the binary was compiled for via `cfg!`.
//! - `Methods::Identity::AppName() -> String`: returns `VSCODE_APP_NAME`, else
//!   `"VS Code"`.
//! - `Methods::Identity::AppRoot() -> Option<String>`: returns
//!   `VSCODE_APP_ROOT` when set.
//! - `Methods::Identity::AppHost() -> String`: returns `VSCODE_APP_HOST`, else
//!   `"desktop"`.
//! - `Methods::Identity::Language() -> String`: returns `VSCODE_LANGUAGE`, else
//!   `LANG`/`LC_ALL` without its locale suffix, else `"en"`.
//! - `Methods::Identity::{MachineID, SessionID} -> String`: return
//!   `VSCODE_MACHINE_ID` / `VSCODE_SESSION_ID` when set; otherwise the machine
//!   id is a stable 16-hex-digit digest (`"grove-<16 hex>"`) of the lowercased
//!   `COMPUTERNAME`/`HOSTNAME` (or of `"machine"` when neither is set) and the
//!   session id is a fresh per-facade UUID (`"grove-<uuid>"`). The hostname is
//!   never returned in clear text.
//! - `Methods::Identity::RemoteName() -> Option<String>`: returns
//!   `VSCODE_REMOTE_NAME` when set.
//! - `Methods::Platform::Shell() -> String`: returns `SHELL` (Unix) or
//!   `COMSPEC` (Windows), else `"sh"`.
//! - `Methods::Platform::UIKind() -> String`: returns `VSCODE_UI_KIND`, else
//!   `"desktop"`.
//! - `Methods::Platform::URIScheme() -> String`: returns `VSCODE_URI_SCHEME`,
//!   else `"vscode"`.
//! - `Methods::Capabilities::LogLevel() -> String`: returns `VSCODE_LOG_LEVEL`,
//!   else `"info"`.
//! - `Methods::Capabilities::{IsNewAppInstall, IsTelemetryEnabled, IsPortable,
//!   IsWeb, IsMobile} -> bool`: environment-derived capability flags (`true`
//!   only for telemetry by default).
//! - `Methods::Construction::NewWithTransport::NewWithTransport(<Transport>) ->
//!   Self`: builds the namespace with a Mountain transport so the host
//!   round-trips below are live; `Methods::Construction::New::new()` leaves it
//!   unwired.
//! - `Methods::Clipboard::ClipboardReadText() -> Result<Option<String>,
//!   String>`: round-trips `nativeHost:readClipboardText`; `None` without a
//!   transport.
//! - `Methods::Clipboard::ClipboardWriteText(<Text>) -> Result<(), String>`:
//!   round-trips `nativeHost:writeClipboardText`; refuses without a transport.
//! - `Methods::External::OpenExternal(<URI>) -> Result<bool, String>`:
//!   round-trips `nativeHost:openExternal` and reports whether the host
//!   accepted the open; `false` without a transport.
//! - `Methods::External::AsExternalURI(<URI>) -> Result<String, String>`:
//!   round-trips `env:asExternalUri` and returns the resolved URI; without a
//!   transport the URI is returned unchanged (the local no-op VS Code
//!   specifies).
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
//! - `AsExternalURI` parses only the common string/object reply shapes; an
//!   object reply must carry `uri` or `scheme`/`authority`/`path` fields.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Methods`: `Capabilities`, `Clipboard`, `Construction`, `External`,
//!   `Identity`, `Platform`, `Transport`.
//! - `Default`: the `Default` impl.
//! - `Test`: the environment tests.

pub mod Default;

pub mod Methods;

#[cfg(test)]
mod Test;

/// Environment namespace
#[derive(Debug, Clone)]
pub struct ExtensionSurfaceEnvironment {
	/// Optional transport to Mountain for host UI round-trips.
	pub(in crate::API::VSCode::ExtensionSurface::Environment) transport:
		Option<Arc<Transport>>,

	/// Session id generated for this facade when `VSCODE_SESSION_ID` is unset.
	pub(in crate::API::VSCode::ExtensionSurface::Environment) session_id:
		String,
}

use std::sync::Arc;

use serde_json;

use crate::{
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};

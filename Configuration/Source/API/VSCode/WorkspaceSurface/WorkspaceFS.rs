//! # VSCode::WorkspaceSurface::WorkspaceFS: the `vscode.workspace.fs` surface
//!
//! ## Contract
//!
//! - `Methods::Construction::{New, NewWithTransport}`: build the namespace with
//!   an optional Mountain transport.
//! - `Methods::Operations::ReadFile(<URI>) -> Result<Vec<u8>, String>`,
//!   `WriteFile(<URI>, <Content>) -> Result<(), String>`, `Stat(<URI>) ->
//!   Result<Option<FileStat>, String>`, `ReadDirectory(<URI>) ->
//!   Result<Vec<(String, u32)>, String>`, `CreateDirectory(<URI>)`,
//!   `Delete(<URI>, <Options>)`, `Rename(<Source>, <Target>, <Options>)` and
//!   `Copy(<Source>, <Target>, <Options>)`: round-trip the matching Mountain
//!   `file:*` request (`file:read`, `file:write`, `file:stat`, `file:readdir`,
//!   `file:mkdir`, `file:delete`, `file:rename`, `file:copy`) and parse its
//!   reply. `file:*` is the real Wind/Mountain filesystem family; the old
//!   `workspace:fs*` names had no handler.
//! - `MUST` require a transport: without one every method returns
//!   `Err("<method> requires a transport")` rather than falling back to an
//!   unrestricted local filesystem (mechanism: `Result`).
//! - `ReadFile` accepts a byte array, a base64 string or an object with
//!   `base64`/`contentBase64`/`buffer`/`bytes`/`data`/`content`; the
//!   `file:read` reply `{ buffer: <base64> }` is decoded directly. `WriteFile`
//!   sends the URI argument and `{ buffer: <base64> }`, which Mountain's
//!   `BufferBytes` decoder accepts.
//! - `ReadDirectory` accepts entries as `[name, type]` arrays or `{name, type}`
//!   objects and returns `(name, file_type)` pairs. A reply that is not an
//!   array or an object carrying an `entries`/`items` array is refused with an
//!   explicit error, as is an entry without a string `name`; an explicit empty
//!   array still means an empty directory.
//! - `ReadFile` and `ReadDirectory` return `Err` when the host replies JSON
//!   `null` instead of treating it as empty content.
//! - `file:` URIs are sent as `{ external: <uri> }` so Mountain's
//!   `PathExtraction` strips the scheme and normalises Windows drive paths;
//!   plain paths are sent as `{ fsPath: <path> }`; other URI schemes are
//!   refused with an explicit error because no `file:*` handler can serve them.
//!
//! ## Limits
//!
//! - Content travels as JSON, so binary payloads are base64-encoded on both
//!   paths.
//! - `Stat` fills missing fields with zero; it does not synthesize a file type
//!   from an unknown scheme.
//! - `Delete` options (`recursive`, `useTrash`) are forwarded to `file:delete`;
//!   `Rename`/`Copy` ignore options because the host handlers take only source
//!   and target.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Default`: the `Default` impl.
//! - `FileStat`: the file metadata struct.
//! - `Methods`: `Construction`, `Operations`, `Support`.
//! - `Support`: `ParseBytes`, `ParseFileStat`.

pub mod Default;

pub mod FileStat;

pub mod Methods;

pub mod Support;

/// Workspace filesystem namespace.
#[derive(Debug, Clone)]
pub struct WorkspaceSurfaceWorkspaceFS {
	/// Optional transport to Mountain.
	pub(in crate::API::VSCode::WorkspaceSurface::WorkspaceFS) transport:
		Option<Arc<Transport>>,
}

use std::sync::Arc;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};

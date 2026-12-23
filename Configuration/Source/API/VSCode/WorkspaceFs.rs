//! # VSCode::WorkspaceFs: the `vscode.workspace.fs` surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an optional Mountain transport.
//! - `ReadFile(<Uri>) -> Result<Vec<u8>, String>`,
//!   `WriteFile(<Uri>, <Content>) -> Result<(), String>`,
//!   `Stat(<Uri>) -> Result<Option<FileStat>, String>`,
//!   `ReadDirectory(<Uri>) -> Result<Vec<(String, u32)>, String>`,
//!   `CreateDirectory(<Uri>)`, `Delete(<Uri>, <Options>)`,
//!   `Rename(<Source>, <Target>, <Options>)` and
//!   `Copy(<Source>, <Target>, <Options>)`: round-trip the matching
//!   Mountain `file:*` request (`file:read`, `file:write`, `file:stat`,
//!   `file:readdir`, `file:mkdir`, `file:delete`, `file:rename`,
//!   `file:copy`) and parse its reply. `file:*` is the real Wind/Mountain
//!   filesystem family; the old `workspace:fs*` names had no handler.
//! - `MUST` require a transport: without one every method returns
//!   `Err("<method> requires a transport")` rather than falling back to an
//!   unrestricted local filesystem (mechanism: `Result`).
//! - `ReadFile` accepts a byte array, a base64 string or an object with
//!   `base64`/`contentBase64`/`buffer`/`bytes`/`data`/`content`; the
//!   `file:read` reply `{ buffer: <base64> }` is decoded directly.
//!   `WriteFile` sends the URI argument and `{ buffer: <base64> }`, which
//!   Mountain's `BufferBytes` decoder accepts.
//! - `ReadDirectory` accepts entries as `[name, type]` arrays or
//!   `{name, type}` objects and returns `(name, file_type)` pairs. A reply
//!   that is not an array or an object carrying an `entries`/`items` array is
//!   refused with an explicit error, as is an entry without a string `name`;
//!   an explicit empty array still means an empty directory.
//! - `ReadFile` and `ReadDirectory` return `Err` when the host replies JSON
//!   `null` instead of treating it as empty content.
//! - `file:` URIs are sent as `{ external: <uri> }` so Mountain's
//!   `PathExtraction` strips the scheme and normalises Windows drive paths;
//!   plain paths are sent as `{ fsPath: <path> }`; other URI schemes are
//!   refused with an explicit error because no `file:*` handler can serve
//!   them.
//!
//! ## Limits
//!
//! - Content travels as JSON, so binary payloads are base64-encoded on both
//!   paths.
//! - `Stat` fills missing fields with zero; it does not synthesize a file type
//!   from an unknown scheme.
//! - `Delete` options (`recursive`, `useTrash`) are forwarded to
//!   `file:delete`; `Rename`/`Copy` ignore options because the host handlers
//!   take only source and target.

use std::sync::Arc;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{Transport::Strategy::Transport, dev_log};

/// Metadata returned by `workspace.fs.stat`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileStat {
	/// VS Code `FileType` bits.
	#[serde(rename = "type")]
	pub r#type:u32,

	/// Creation timestamp in milliseconds since the Unix epoch.
	pub ctime:u64,

	/// Modification timestamp in milliseconds since the Unix epoch.
	pub mtime:u64,

	/// Size in bytes.
	pub size:u64,
}

/// Workspace filesystem namespace.
#[derive(Debug, Clone)]
pub struct WorkspaceFs {
	/// Optional transport to Mountain.
	transport:Option<Arc<Transport>>,
}

impl WorkspaceFs {
	/// Create a new filesystem namespace with no transport.
	pub fn new() -> Self { Self { transport:None } }

	/// Create a filesystem namespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self { transport:Some(transport) }
	}

	/// Send one request over the transport and parse its JSON reply.
	async fn Request(
		&self,

		method:&str,

		parameters:serde_json::Value,
	) -> Result<Option<serde_json::Value>, String> {
		let Some(Transport) = &self.transport else {
			return Err(format!("{} requires a transport", method));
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

	/// Read the entire contents of the file at `uri`.
	pub async fn ReadFile(&self, uri:&str) -> Result<Vec<u8>, String> {
		let Argument = Self::Path_Argument(uri, "workspace:fsReadFile")?;

		let Reply = self
			.Request("file:read", serde_json::json!([Argument]))
			.await?;

		let Some(Value) = Reply else {
			return Err("file:read: host returned no reply".to_string());
		};

		ParseBytes(&Value, "file:read")
	}

	/// Write `content` to the file at `uri`, replacing its contents.
	pub async fn WriteFile(
		&self,

		uri:&str,

		content:&[u8],
	) -> Result<(), String> {
		let Argument = Self::Path_Argument(uri, "workspace:fsWriteFile")?;

		let Encoded = base64::engine::general_purpose::STANDARD.encode(content);

		self.Request(
			"file:write",
			serde_json::json!([Argument, { "buffer": Encoded }]),
		)
		.await?;

		Ok(())
	}

	/// Retrieve metadata about the file at `uri`.
	pub async fn Stat(&self, uri:&str) -> Result<Option<FileStat>, String> {
		let Argument = Self::Path_Argument(uri, "workspace:fsStat")?;

		let Reply = self
			.Request("file:stat", serde_json::json!([Argument]))
			.await?;

		let Some(Value) = Reply else {
			return Ok(None);
		};

		Ok(Some(ParseFileStat(&Value)))
	}

	/// List the entries of the directory at `uri`.
	pub async fn ReadDirectory(
		&self,
		uri:&str,
	) -> Result<Vec<(String, u32)>, String> {
		let Argument = Self::Path_Argument(uri, "workspace:fsReadDirectory")?;

		let Reply = self
			.Request("file:readdir", serde_json::json!([Argument]))
			.await?;

		let Some(Value) = Reply else {
			return Err("file:readdir: host returned no reply".to_string());
		};

		let Items = match Value {
			serde_json::Value::Array(Items) => Items,

			serde_json::Value::Object(Object) => {
				Object
					.get("entries")
					.or_else(|| Object.get("items"))
					.and_then(serde_json::Value::as_array)
					.cloned()
					.ok_or_else(|| {
						"file:readdir: reply object has no entries/items array"
							.to_string()
					})?
			},

			_ => {
				return Err(
					"file:readdir: reply is not an array or { entries | items }"
						.to_string(),
				)
			},
		};

		let mut Entries = Vec::with_capacity(Items.len());

		for Item in Items {
			match Item {
				serde_json::Value::Array(Parts) => {
					let Name = Parts
						.first()
						.and_then(serde_json::Value::as_str)
						.map(String::from)
						.ok_or_else(|| {
							"file:readdir: entry array has no string name"
								.to_string()
						})?;

					let FileType = Parts
						.get(1)
						.and_then(serde_json::Value::as_u64)
						.unwrap_or(0) as u32;

					Entries.push((Name, FileType));
				},

				serde_json::Value::Object(Object) => {
					let Name = Object
						.get("name")
						.and_then(serde_json::Value::as_str)
						.map(String::from)
						.ok_or_else(|| {
							"file:readdir: entry object has no string name"
								.to_string()
						})?;

					let FileType = Object
						.get("type")
						.or_else(|| Object.get("fileType"))
						.and_then(serde_json::Value::as_u64)
						.unwrap_or(0) as u32;

					Entries.push((Name, FileType));
				},

				_ => {
					return Err(
						"file:readdir: entry is not an array or object"
							.to_string(),
					)
				},
			}
		}

		Ok(Entries)
	}

	/// Create the directory at `uri` (and any missing parents).
	pub async fn CreateDirectory(&self, uri:&str) -> Result<(), String> {
		let Argument = Self::Path_Argument(uri, "workspace:fsCreateDirectory")?;

		self.Request("file:mkdir", serde_json::json!([Argument])).await?;

		Ok(())
	}

	/// Delete the file or directory at `uri`.
	pub async fn Delete(
		&self,

		uri:&str,

		options:Option<serde_json::Value>,
	) -> Result<(), String> {
		let Argument = Self::Path_Argument(uri, "workspace:fsDelete")?;

		let Options = options.unwrap_or_else(|| serde_json::json!({}));

		self.Request("file:delete", serde_json::json!([Argument, Options]))
			.await?;

		Ok(())
	}

	/// Rename `source` to `target`.
	pub async fn Rename(
		&self,

		source:&str,

		target:&str,

		options:Option<serde_json::Value>,
	) -> Result<(), String> {
		let _ = options;

		let Source_Argument =
			Self::Path_Argument(source, "workspace:fsRename")?;

		let Target_Argument =
			Self::Path_Argument(target, "workspace:fsRename")?;

		self.Request(
			"file:rename",
			serde_json::json!([Source_Argument, Target_Argument]),
		)
		.await?;

		Ok(())
	}

	/// Copy `source` to `target`.
	pub async fn Copy(
		&self,

		source:&str,

		target:&str,

		options:Option<serde_json::Value>,
	) -> Result<(), String> {
		let _ = options;

		let Source_Argument =
			Self::Path_Argument(source, "workspace:fsCopy")?;

		let Target_Argument =
			Self::Path_Argument(target, "workspace:fsCopy")?;

		self.Request(
			"file:copy",
			serde_json::json!([Source_Argument, Target_Argument]),
		)
		.await?;

		Ok(())
	}

	/// Build the positional argument Mountain's `PathExtraction` accepts.
	///
	/// `file://` URIs travel as `{ external }` so the host strips the scheme
	/// and normalises Windows drive paths; plain paths travel as `{ fsPath }`
	/// and are used verbatim. Other schemes have no `file:*` backend, so they
	/// are refused explicitly instead of being treated as a relative path.
	fn Path_Argument(uri:&str, method:&str) -> Result<serde_json::Value, String> {
		if uri.starts_with("file:") {
			let Rest = uri.strip_prefix("file:").unwrap_or("");

			let Normalized = if Rest.starts_with("//") {
				uri.to_string()
			} else if Rest.starts_with('/') {
				format!("file://{}", Rest)
			} else {
				format!("file:///{}", Rest)
			};

			return Ok(serde_json::json!({ "external": Normalized }));
		}

		if let Some((Prefix, _Rest)) = uri.split_once(':') {
			let IsDrive = Prefix.len() == 1
				&& Prefix.as_bytes()[0].is_ascii_alphabetic();

			let IsPathLike = Prefix.contains('/') || Prefix.contains('\\');

			if !Prefix.is_empty() && !IsDrive && !IsPathLike {
				return Err(format!(
					"{}: URI scheme '{}' has no host file handler",
					method, Prefix
				));
			}
		}

		Ok(serde_json::json!({ "fsPath": uri }))
	}
}

impl Default for WorkspaceFs {
	fn default() -> Self { Self::new() }
}

/// Parse a byte payload returned by the host.
fn ParseBytes(Value:&serde_json::Value, method:&str) -> Result<Vec<u8>, String> {
	match Value {
		serde_json::Value::Array(Items) => {
			Items
				.iter()
				.map(|Item| {
					Item.as_u64()
						.and_then(|Byte| u8::try_from(Byte).ok())
						.ok_or_else(|| {
							format!(
								"{}: byte array contains a non-byte value",
								method
							)
						})
				})
				.collect()
		},

		serde_json::Value::String(Text) => {
			base64::engine::general_purpose::STANDARD
				.decode(Text)
				.map_err(|e| format!("{}: invalid base64: {}", method, e))
		},

		serde_json::Value::Object(Object) => {
			if let Some(serde_json::Value::String(Text)) = Object.get("base64") {
				base64::engine::general_purpose::STANDARD
					.decode(Text)
					.map_err(|e| format!("{}: invalid base64: {}", method, e))
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("contentBase64")
			{
				base64::engine::general_purpose::STANDARD
					.decode(Text)
					.map_err(|e| format!("{}: invalid base64: {}", method, e))
			} else if let Some(Inner) = Object.get("buffer") {
				ParseBytes(Inner, method)
			} else if let Some(Inner) = Object.get("bytes") {
				ParseBytes(Inner, method)
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("data")
			{
				base64::engine::general_purpose::STANDARD
					.decode(Text)
					.map_err(|e| format!("{}: invalid base64: {}", method, e))
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("content")
			{
				base64::engine::general_purpose::STANDARD
					.decode(Text)
					.map_err(|e| format!("{}: invalid base64: {}", method, e))
			} else {
				Err(format!(
					"{}: object reply has no base64/contentBase64/buffer/bytes/data/content field",
					method
				))
			}
		},

		_ => Err(format!(
			"{}: reply is not a byte array, base64 string or object",
			method
		)),
	}
}

/// Parse a `FileStat` reply, filling missing fields with zero.
fn ParseFileStat(Value:&serde_json::Value) -> FileStat {
	let Object = match Value {
		serde_json::Value::Object(Object) => Some(Object),

		_ => None,
	};

	let Field = |Names:&[&str]| -> u64 {
		Object
			.and_then(|Object| {
				Names
					.iter()
					.find_map(|Name| Object.get(*Name))
					.and_then(serde_json::Value::as_u64)
			})
			.unwrap_or(0)
	};

	FileStat {
		ctime:Field(&["ctime", "creationTime"]),

		mtime:Field(&["mtime", "modificationTime"]),

		r#type:Field(&["type", "fileType"]) as u32,

		size:Field(&["size"]),
	}
}

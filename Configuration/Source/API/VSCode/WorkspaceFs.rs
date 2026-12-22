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
//!   `workspace:fs*` request and parse its reply.
//! - `MUST` require a transport: without one every method returns
//!   `Err("<method> requires a transport")` rather than falling back to an
//!   unrestricted local filesystem (mechanism: `Result`).
//! - `ReadFile` accepts a byte array, a base64 string or an object with
//!   `base64`/`bytes`/`data`/`content`; `WriteFile` sends
//!   `{uri, contentBase64, contentLength}`.
//! - `ReadDirectory` accepts entries as `[name, type]` arrays or
//!   `{name, type}` objects and returns `(name, file_type)` pairs.
//!
//! ## Limits
//!
//! - Content travels as JSON, so binary payloads are base64-encoded on the
//!   write path and may be base64-encoded by the host on the read path.
//! - `Stat` fills missing fields with zero; it does not synthesize a file type
//!   from an unknown scheme.
//! - `Delete`/`Rename`/`Copy` options are forwarded unchanged as JSON.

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
		let Reply = self
			.Request("workspace:fsReadFile", serde_json::json!({ "uri": uri }))
			.await?;

		let Some(Value) = Reply else {
			return Ok(Vec::new());
		};

		ParseBytes(&Value, "workspace:fsReadFile")
	}

	/// Write `content` to the file at `uri`, replacing its contents.
	pub async fn WriteFile(
		&self,

		uri:&str,

		content:&[u8],
	) -> Result<(), String> {
		let Encoded = base64::engine::general_purpose::STANDARD.encode(content);

		self.Request(
			"workspace:fsWriteFile",
			serde_json::json!({
				"contentBase64": Encoded,
				"contentLength": content.len(),
				"uri": uri,
			}),
		)
		.await?;

		Ok(())
	}

	/// Retrieve metadata about the file at `uri`.
	pub async fn Stat(&self, uri:&str) -> Result<Option<FileStat>, String> {
		let Reply = self
			.Request("workspace:fsStat", serde_json::json!({ "uri": uri }))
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
		let Reply = self
			.Request(
				"workspace:fsReadDirectory",
				serde_json::json!({ "uri": uri }),
			)
			.await?;

		let Some(Value) = Reply else {
			return Ok(Vec::new());
		};

		let Items = match Value {
			serde_json::Value::Array(Items) => Items,

			serde_json::Value::Object(Object) => {
				Object
					.get("entries")
					.or_else(|| Object.get("items"))
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default()
			},

			_ => Vec::new(),
		};

		Ok(Items
			.into_iter()
			.filter_map(|Item| {
				match Item {
					serde_json::Value::Array(Parts) => {
						let Name = Parts
							.first()
							.and_then(serde_json::Value::as_str)
							.map(String::from)?;

						let FileType = Parts
							.get(1)
							.and_then(serde_json::Value::as_u64)
							.unwrap_or(0) as u32;

						Some((Name, FileType))
					},

					serde_json::Value::Object(Object) => {
						let Name = Object
							.get("name")
							.and_then(serde_json::Value::as_str)
							.map(String::from)?;

						let FileType = Object
							.get("type")
							.or_else(|| Object.get("fileType"))
							.and_then(serde_json::Value::as_u64)
							.unwrap_or(0) as u32;

						Some((Name, FileType))
					},

					_ => None,
				}
			})
			.collect())
	}

	/// Create the directory at `uri` (and any missing parents).
	pub async fn CreateDirectory(&self, uri:&str) -> Result<(), String> {
		self.Request(
			"workspace:fsCreateDirectory",
			serde_json::json!({ "uri": uri }),
		)
		.await?;

		Ok(())
	}

	/// Delete the file or directory at `uri`.
	pub async fn Delete(
		&self,

		uri:&str,

		options:Option<serde_json::Value>,
	) -> Result<(), String> {
		self.Request(
			"workspace:fsDelete",
			serde_json::json!({ "options": options, "uri": uri }),
		)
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
		self.Request(
			"workspace:fsRename",
			serde_json::json!({
				"options": options,
				"source": source,
				"target": target,
			}),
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
		self.Request(
			"workspace:fsCopy",
			serde_json::json!({
				"options": options,
				"source": source,
				"target": target,
			}),
		)
		.await?;

		Ok(())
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
					"{}: object reply has no base64/bytes/data/content field",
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

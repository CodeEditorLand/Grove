//! # VSCode::Workspace: the `vscode.workspace` surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build a
//!   namespace with an optional Mountain transport.
//! - `WorkspaceFolders() -> Vec<WorkspaceFolder>`: returns the cached folders
//!   (empty until `WorkspaceFoldersAsync` or `Prime` fills them).
//! - `WorkspaceFoldersAsync() -> Vec<WorkspaceFolder>`: sends
//!   `workspaces:getFolders`, stores the parsed folders in the cache and
//!   returns them; an empty list on missing transport, serialization, transport
//!   or parse failure.
//! - `Prime(<Folders>)`: stores folders in the cache for the sync accessor.
//! - `GetConfiguration(<Section>) -> WorkspaceConfiguration`: returns a
//!   configuration handle sharing the transport.
//! - `FindFiles(<Include>, <Exclude>) -> Result<Vec<String>, String>`: forwards
//!   `workspace:findFiles` when wired and returns `Ok(Vec::new())`.
//! - `OpenTextDocument(<Uri>) -> Result<Option<String>, String>`: forwards
//!   `workspace:openTextDocument` when wired and returns `Ok(None)`.
//! - `AsRelativePath(<Path>) -> String`: returns `Path` relative to the first
//!   cached workspace folder root that prefixes it, else `Path` unchanged.
//! - `MUST` return an empty list rather than an error when a folder query fails
//!   (mechanism: `G!` default and `match` on `send`).
//!
//! ## Limits
//!
//! - `WorkspaceFolders` reads only the cache; call `WorkspaceFoldersAsync` or
//!   `Prime` first for live data.
//! - Logs transport errors without surfacing them.

use std::sync::{Arc, RwLock};

use serde::{Deserialize, Serialize};

use crate::{Transport::Strategy::Transport, dev_log};

use super::WorkspaceConfiguration::WorkspaceConfiguration;

/// Workspace namespace
#[derive(Debug, Clone)]
pub struct Workspace {

	/// Optional transport to Mountain for configuration calls.
	transport:Option<Arc<Transport>>,

	/// Cached workspace folders for the synchronous accessor.
	folders:Arc<RwLock<Vec<WorkspaceFolder>>>,
}

impl Workspace {

	/// Create a new Workspace instance
	pub fn new() -> Self {
		Self { folders:Arc::new(RwLock::new(Vec::new())), transport:None }
	}

	/// Create a Workspace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			folders:Arc::new(RwLock::new(Vec::new())),

			transport:Some(transport),
		}
	}

	/// Store folders in the cache for `WorkspaceFolders`.
	pub fn Prime(&self, folders:Vec<WorkspaceFolder>) {
		if let Ok(mut Cache) = self.folders.write() {
			*Cache = folders;
		}
	}

	/// Get workspace folders (sync) from the cache.
	///
	/// Returns the folders last fetched by `WorkspaceFoldersAsync` or set by
	/// `Prime`; empty until then.
	pub fn WorkspaceFolders(&self) -> Vec<WorkspaceFolder> {
		self.folders.read().map(|Cache| Cache.clone()).unwrap_or_default()
	}

	/// Get workspace folders by querying Mountain via the transport.
	///
	/// Falls back to an empty vec on any transport or parse error.
	pub async fn WorkspaceFoldersAsync(&self) -> Vec<WorkspaceFolder> {
		let t = G!(Let_Some(&self.transport, t, {
			return Vec::new();
		}));

		let msg = serde_json::json!({"method":"workspaces:getFolders","parameters":{}});

		let Ok(bytes) = serde_json::to_vec(&msg) else {
			return Vec::new();
		};

		match t.send(&bytes).await {
			Ok(response) => {
				match serde_json::from_slice::<Vec<WorkspaceFolder>>(&response)

				{
					Ok(Folders) => {
						self.Prime(Folders.clone());

						Folders
					},

					Err(e) => {
						dev_log!(
							"workspace",

							"[WorkspaceFoldersAsync] parse error: {}",

							e
						);

						Vec::new()
					},
				}
			},

			Err(e) => {
				dev_log!("workspace", "[WorkspaceFoldersAsync] error: {}", e);

				Vec::new()
			},
		}
	}

	/// Get workspace configuration
	pub fn GetConfiguration(
		&self,

		section:Option<String>,
	) -> WorkspaceConfiguration {
		match &self.transport {
			Some(t) => {
				WorkspaceConfiguration::NewWithTransport(section, Arc::clone(t))
			},

			None => WorkspaceConfiguration::new(section),
		}
	}

	/// Find files matching `Include` and excluding `Exclude`; returns an empty
	/// list when no UI round-trip is available.
	pub async fn FindFiles(
		&self,

		include:Option<String>,

		exclude:Option<String>,
	) -> Result<Vec<String>, String> {
		if let Some(t) = &self.transport {
			let msg = serde_json::json!({
				"method": "workspace:findFiles",
				"parameters": { "exclude": exclude, "include": include }
			});

			if let Ok(bytes) = serde_json::to_vec(&msg) {
				let t = Arc::clone(t);

				tokio::spawn(async move {
					let _ = t.SendNoResponse(&bytes).await;
				});
			}
		}

		Ok(Vec::new())
	}

	/// Open the text document at `Uri`; returns `None` when no UI round-trip is
	/// available.
	pub async fn OpenTextDocument(
		&self,

		uri:String,
	) -> Result<Option<String>, String> {
		if let Some(t) = &self.transport {
			let msg = serde_json::json!({
				"method": "workspace:openTextDocument",
				"parameters": { "uri": uri }
			});

			if let Ok(bytes) = serde_json::to_vec(&msg) {
				let t = Arc::clone(t);

				tokio::spawn(async move {
					let _ = t.SendNoResponse(&bytes).await;
				});
			}
		}

		Ok(None)
	}

	/// Return `Path` relative to the first cached workspace folder whose root
	/// is a prefix of it; otherwise return `Path` unchanged.
	///
	/// A folder root is its `file://` URI without the scheme (percent-encoding
	/// is not decoded). On Windows the URI's leading `/` before the drive
	/// letter (`/C:/...`) is URI syntax, not part of the filesystem path, and
	/// is removed so a native `C:\...` path still strips the folder root.
	pub fn AsRelativePath(&self, Path:&str) -> String {
		for Folder in self.WorkspaceFolders() {
			let mut Root = Folder
				.uri
				.strip_prefix("file://")
				.unwrap_or(&Folder.uri)
				.trim_end_matches('/')
				.to_string();

			#[cfg(windows)]
			if Root.starts_with('/') {
				let Bytes = Root.as_bytes();

				if Bytes.len() >= 3
					&& Bytes[1].is_ascii_alphabetic()

					&& Bytes[2] == b':'
				{
					Root.remove(0);
				}
			}

			if let Ok(Rest) =
				std::path::Path::new(Path).strip_prefix(Root.as_str())

			{
				return Rest.display().to_string();
			}
		}

		Path.to_string()
	}
}

/// A workspace folder entry with URI, name and ordinal index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceFolder {

	/// The uri of the workspace folder
	pub uri:String,

	/// The name of the workspace folder
	pub name:String,

	/// The ordinal number of the workspace folder
	pub index:u32,
}

#[cfg(test)]
mod Test {
	use super::*;

	#[tokio::test]
	async fn FindFilesAndOpenTextDocumentReturnEmptyWithoutTransport() {
		let Workspace = Workspace::new();

		assert_eq!(Workspace.FindFiles(None, None).await, Ok(Vec::new()));

		assert_eq!(
			Workspace.OpenTextDocument("file:///tmp/water".to_string()).await,

			Ok(None)
		);
	}

	#[test]
	fn AsRelativePathStripsFolderRoot() {
		let Root = std::env::temp_dir().join("grove-workspace-relative-test");

		let RootText = Root.to_string_lossy().replace('\\', "/");

		let Uri = if RootText.starts_with('/') {
			format!("file://{RootText}")
		} else {
			format!("file:///{RootText}")
		};

		let Workspace = Workspace::new();

		Workspace.Prime(vec![WorkspaceFolder {
			uri:Uri,
			name:"root".to_string(),
			index:0,
		}]);

		let File = Root.join("src").join("main.rs");

		assert_eq!(
			Workspace.AsRelativePath(&File.to_string_lossy()),

			std::path::Path::new("src").join("main.rs").display().to_string()
		);
	}
}

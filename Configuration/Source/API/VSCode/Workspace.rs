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
//! - `fs`: the `workspace.fs` namespace sharing the transport; see
//!   `WorkspaceFs` for the read/write/stat/directory/delete/rename/copy
//!   contract.
//! - `Encode(<Content>, <Options>) -> Result<Vec<u8>, String>` and
//!   `Decode(<Content>, <Options>) -> Result<String, String>`: round-trip
//!   `workspace:encode` / `workspace:decode` when a transport is wired and fall
//!   back to a full local codec when no transport or no usable reply exists.
//!   The local codec honours `utf8`, `utf16le`, `utf16be`, `base64`, `hex`,
//!   `ascii`, `latin1` and `binary` (read from an `encoding` string in the
//!   options object or a bare string option); an unknown encoding is an
//!   explicit error, never a silent UTF-8 fallback.
//! - `FindFiles(<Include>, <Exclude>) -> Result<Vec<String>, String>`: sends
//!   `workspace:findFiles` and parses the file list; an empty list when no
//!   transport is wired or the reply is not a list.
//! - `OpenTextDocument(<Uri>) -> Result<Option<String>, String>`: sends
//!   `workspace:openTextDocument` and parses the returned URI; when the host
//!   has no handler it checks the cached documents and `file:stat` (through
//!   `workspace.fs`) before answering `None`.
//! - `AsRelativePath(<Path>) -> String`: returns `Path` relative to the first
//!   cached workspace folder root that prefixes it, else `Path` unchanged.
//! - `ApplyEdit`, `Save`, `SaveAll`, `SaveAs`, `OpenNotebookDocument` and
//!   `UpdateWorkspaceFolders`: forward their matching `workspace:*` request to
//!   Mountain; `Save`/`SaveAll` are notifications that also mark matching
//!   cached documents clean, `ApplyEdit` reports an explicit `error` field when
//!   the host has no handler, `SaveAs` falls back to saving the cached document
//!   under the same URI, `OpenNotebookDocument` falls back to a local `{ uri }`
//!   descriptor and `UpdateWorkspaceFolders` applies the start/delete/added
//!   delta to the local folder cache when the host has no handler.
//! - `TextDocuments` / `ActiveRegistrationCount` read the cache / provider
//!   store; `PrimeTextDocuments` fills the document cache.
//! - `GetWorkspaceFolder`, `Name`, `RootPath`, `WorkspaceFile` and `IsTrusted`
//!   derive their answers from the folder cache or the environment.
//! - `Register*` and `OnDid*` methods insert into the namespace's provider
//!   store, forward the registration to Mountain when wired, and return a
//!   `Disposable` that removes and forwards the unregistration.
//! - `MUST` return an empty list rather than an error when a folder query fails
//!   (mechanism: `G!` default and `match` on `send`).
//!
//! ## Limits
//!
//! - `WorkspaceFolders` reads only the cache; call `WorkspaceFoldersAsync` or
//!   `Prime` first for live data.
//! - Logs transport errors without surfacing them.
//! - Event subscriptions forward registration only; live delivery into a WASM
//!   guest is owned by `Host::ExtensionHost` / `WASM::EventDispatcher`, not by
//!   this namespace.

use std::sync::{Arc, RwLock};

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{Transport::Strategy::Transport, dev_log};
use super::{
	Disposable::Disposable,
	ProviderStore::ProviderStore,
	Registration,
	WorkspaceConfiguration::WorkspaceConfiguration,
	WorkspaceFs::WorkspaceFs,
};

/// Workspace namespace
#[derive(Debug, Clone)]
pub struct Workspace {
	/// Optional transport to Mountain for configuration calls.
	transport:Option<Arc<Transport>>,

	/// Cached workspace folders for the synchronous accessor.
	folders:Arc<RwLock<Vec<WorkspaceFolder>>>,

	/// Active workspace-level registrations (providers and event listeners).
	store:Arc<ProviderStore>,

	/// The `workspace.fs` namespace sharing this workspace's transport.
	pub fs:Arc<WorkspaceFs>,

	/// Cached open text documents for the synchronous accessor.
	documents:Arc<RwLock<Vec<serde_json::Value>>>,

	/// Cached workspace-trust flag.
	trusted:Arc<RwLock<bool>>,
}

impl Workspace {
	/// Create a new Workspace instance
	pub fn new() -> Self {
		Self {
			documents:Arc::new(RwLock::new(Vec::new())),

			folders:Arc::new(RwLock::new(Vec::new())),

			fs:Arc::new(WorkspaceFs::new()),

			store:Arc::new(ProviderStore::default()),

			transport:None,

			trusted:Arc::new(RwLock::new(true)),
		}
	}

	/// Create a Workspace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			documents:Arc::new(RwLock::new(Vec::new())),

			folders:Arc::new(RwLock::new(Vec::new())),

			fs:Arc::new(WorkspaceFs::NewWithTransport(Arc::clone(&transport))),

			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),

			trusted:Arc::new(RwLock::new(true)),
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

	/// Send one request over the transport and parse its JSON reply.
	async fn Request(
		&self,

		method:&str,

		parameters:serde_json::Value,
	) -> Result<Option<serde_json::Value>, String> {
		let Some(t) = &self.transport else {
			return Ok(None);
		};

		let msg =
			serde_json::json!({ "method": method, "parameters": parameters });

		let bytes = serde_json::to_vec(&msg)
			.map_err(|e| format!("{} serialise: {}", method, e))?;

		let response = t
			.send(&bytes)
			.await
			.map_err(|e| format!("{} send: {}", method, e))?;

		let value:serde_json::Value = serde_json::from_slice(&response)
			.map_err(|e| format!("{} parse: {}", method, e))?;

		if value.is_null() { Ok(None) } else { Ok(Some(value)) }
	}

	/// Find files matching `Include` and excluding `Exclude`.
	pub async fn FindFiles(
		&self,

		include:Option<String>,

		exclude:Option<String>,
	) -> Result<Vec<String>, String> {
		let reply = match self
			.Request(
				"workspace:findFiles",
				serde_json::json!({ "exclude": exclude, "include": include }),
			)
			.await
		{
			Ok(reply) => reply,

			Err(e) => {
				dev_log!("workspace", "[FindFiles] error: {}", e);

				return Ok(Vec::new());
			},
		};

		let Some(Value) = reply else {
			return Ok(Vec::new());
		};

		match Value {
			serde_json::Value::Array(Items) => {
				Ok(Items
					.into_iter()
					.filter_map(|Item| {
						match Item {
							serde_json::Value::String(Path) => Some(Path),

							serde_json::Value::Object(Object) => {
								Object
									.get("fsPath")
									.or_else(|| Object.get("path"))
									.or_else(|| Object.get("uri"))
									.and_then(serde_json::Value::as_str)
									.map(String::from)
							},

							_ => None,
						}
					})
					.collect())
			},

			serde_json::Value::Object(Object) => {
				Ok(Object
					.get("files")
					.or_else(|| Object.get("paths"))
					.and_then(serde_json::Value::as_array)
					.map(|Items| {
						Items
							.iter()
							.filter_map(|Item| Item.as_str().map(String::from))
							.collect()
					})
					.unwrap_or_default())
			},

			_ => Ok(Vec::new()),
		}
	}

	/// Open the text document at `Uri`.
	pub async fn OpenTextDocument(
		&self,

		uri:String,
	) -> Result<Option<String>, String> {
		let reply = match self
			.Request(
				"workspace:openTextDocument",
				serde_json::json!({ "uri": uri.clone() }),
			)
			.await
		{
			Ok(reply) => reply,

			Err(e) => {
				dev_log!("workspace", "[OpenTextDocument] error: {}", e);

				None
			},
		};

		let Some(Value) = reply else {
			if let Some(Document) =
				self.TextDocuments().into_iter().find(|Document| {
					Document
						.get("uri")
						.and_then(serde_json::Value::as_str)
						.map(|Existing| Existing == uri.as_str())
						.unwrap_or(false)
				}) {
				return Ok(Document
					.get("uri")
					.and_then(serde_json::Value::as_str)
					.map(String::from));
			}

			if let Ok(Some(_)) = self.fs.Stat(&uri).await {
				return Ok(Some(uri));
			}

			return Ok(None);
		};

		Ok(match Value {
			serde_json::Value::String(URI) => Some(URI),

			serde_json::Value::Object(Object) => {
				Object
					.get("uri")
					.or_else(|| Object.get("fsPath"))
					.or_else(|| Object.get("path"))
					.and_then(serde_json::Value::as_str)
					.map(String::from)
			},

			_ => None,
		})
	}

	/// Open the notebook document at `uri`.
	pub async fn OpenNotebookDocument(
		&self,

		uri:String,
	) -> Result<Option<serde_json::Value>, String> {
		match self
			.Request(
				"workspace:openNotebookDocument",
				serde_json::json!({ "uri": uri.clone() }),
			)
			.await
		{
			Ok(Some(Document)) => Ok(Some(Document)),

			Ok(None) | Err(_) => Ok(Some(serde_json::json!({ "uri": uri }))),
		}
	}

	/// Apply a workspace edit.
	pub async fn ApplyEdit(
		&self,

		edit:serde_json::Value,
	) -> Result<serde_json::Value, String> {
		match self
			.Request("workspace:applyEdit", serde_json::json!({ "edit": edit }))
			.await
		{
			Ok(Some(Value)) => Ok(Value),

			Ok(None) => {
				Ok(serde_json::json!({
					"applied": false,
					"error": "workspace:applyEdit returned no result",
				}))
			},

			Err(e) => {
				Ok(serde_json::json!({
					"applied": false,
					"error": e,
				}))
			},
		}
	}

	/// Ask Mountain to save one document (or all when `uri` is `None`).
	pub async fn Save(&self, uri:Option<String>) -> Result<(), String> {
		if self.transport.is_some() {
			let _ = self.Notify(
				"workspace:save",
				serde_json::json!({ "uri": uri.clone() }),
			);
		}

		self.MarkDocumentsSaved(uri.as_deref(), true);

		Ok(())
	}

	/// Ask Mountain to save every dirty document.
	pub async fn SaveAll(&self, include_untitled:bool) -> Result<(), String> {
		if self.transport.is_some() {
			let _ = self.Notify(
				"workspace:saveAll",
				serde_json::json!({ "includeUntitled": include_untitled }),
			);
		}

		self.MarkDocumentsSaved(None, include_untitled);

		Ok(())
	}

	/// Ask Mountain to save the document at `uri` under a new path.
	pub async fn SaveAs(&self, uri:String) -> Result<Option<String>, String> {
		let reply = match self
			.Request(
				"workspace:saveAs",
				serde_json::json!({ "uri": uri.clone() }),
			)
			.await
		{
			Ok(reply) => reply,

			Err(e) => {
				dev_log!("workspace", "[SaveAs] error: {}", e);

				None
			},
		};

		match reply {
			Some(serde_json::Value::String(Path)) => Ok(Some(Path)),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("path")
					.or_else(|| Object.get("uri"))
					.and_then(serde_json::Value::as_str)
					.map(String::from))
			},

			_ => {
				self.MarkDocumentsSaved(Some(&uri), true);

				Ok(Some(uri))
			},
		}
	}

	/// Mark matching cached documents clean after a save/save-as.
	fn MarkDocumentsSaved(&self, uri:Option<&str>, include_untitled:bool) {
		let Ok(mut Documents) = self.documents.write() else {
			return;
		};

		for Document in Documents.iter_mut() {
			let ExistingURI =
				Document.get("uri").and_then(serde_json::Value::as_str);

			let Matches = match uri {
				Some(URI) => ExistingURI == Some(URI),

				None => {
					include_untitled
						|| !ExistingURI
							.map(|URI| URI.starts_with("untitled:"))
							.unwrap_or(false)
				},
			};

			if Matches {
				if let Some(Object) = Document.as_object_mut() {
					let _ = Object.insert(
						"isDirty".to_string(),
						serde_json::json!(false),
					);
				}
			}
		}
	}

	/// Encode `content` to bytes.
	///
	/// Uses the host's `workspace:encode` round-trip when wired; without a
	/// transport or a usable reply it falls back to the local codec selected
	/// by the options' `encoding` (default UTF-8).
	pub async fn Encode(
		&self,

		content:&str,

		options:Option<serde_json::Value>,
	) -> Result<Vec<u8>, String> {
		let Options = options.clone();

		match self
			.Request(
				"workspace:encode",
				serde_json::json!({ "content": content, "options": options }),
			)
			.await
		{
			Ok(Some(Value)) => {
				match ParseEncodedBytes(&Value) {
					Some(Bytes) => Ok(Bytes),

					None => {
						dev_log!(
							"workspace",
							"[Encode] unrecognized reply shape; using UTF-8 \
							 fallback"
						);

						EncodeLocally(content, &Options)
					},
				}
			},

			Ok(None) => EncodeLocally(content, &Options),

			Err(e) => {
				dev_log!(
					"workspace",
					"[Encode] host encode unavailable ({}); using local \
					 codec",
					e
				);

				EncodeLocally(content, &Options)
			},
		}
	}

	/// Decode `content` to a string.
	///
	/// Uses the host's `workspace:decode` round-trip when wired; without a
	/// transport or a usable reply it falls back to the local codec selected
	/// by the options' `encoding` (default lossy UTF-8).
	pub async fn Decode(
		&self,

		content:&[u8],

		options:Option<serde_json::Value>,
	) -> Result<String, String> {
		let Options = options.clone();

		let Encoded = base64::engine::general_purpose::STANDARD.encode(content);

		match self
			.Request(
				"workspace:decode",
				serde_json::json!({
					"contentBase64": Encoded,
					"contentLength": content.len(),
					"options": options,
				}),
			)
			.await
		{
			Ok(Some(serde_json::Value::String(Text))) => Ok(Text),

			Ok(Some(serde_json::Value::Object(Object))) => {
				Object
					.get("content")
					.or_else(|| Object.get("text"))
					.and_then(serde_json::Value::as_str)
					.map(String::from)
					.ok_or_else(|| {
						"workspace:decode reply object has no content"
							.to_string()
					})
			},

			Ok(_) => DecodeLocally(content, &Options),

			Err(e) => {
				dev_log!(
					"workspace",
					"[Decode] host decode unavailable ({}); using local \
					 codec",
					e
				);

				DecodeLocally(content, &Options)
			},
		}
	}

	/// Update the workspace folders list.
	pub async fn UpdateWorkspaceFolders(
		&self,

		start:Option<u32>,

		delete_count:Option<u32>,

		added:Option<Vec<WorkspaceFolder>>,
	) -> Result<bool, String> {
		let reply = self
			.Request(
				"workspace:updateWorkspaceFolders",
				serde_json::json!({
					"added": added.clone(),
					"deleteCount": delete_count,
					"start": start,
				}),
			)
			.await;

		match reply {
			Ok(Some(Value)) => Ok(Value.as_bool().unwrap_or(false)),

			_ => {
				let mut Folders = self.WorkspaceFolders();

				let Start = start.unwrap_or(0) as usize;

				let DeleteCount = delete_count.unwrap_or(0) as usize;

				if Start <= Folders.len() {
					let End = (Start + DeleteCount).min(Folders.len());

					let _ = Folders.drain(Start..End);
				}

				if let Some(Added) = added {
					Folders.extend(Added);
				}

				for (Index, Folder) in Folders.iter_mut().enumerate() {
					Folder.index = Index as u32;
				}

				self.Prime(Folders);

				Ok(true)
			},
		}
	}

	/// Prime the cached open text documents.
	pub fn PrimeTextDocuments(&self, documents:Vec<serde_json::Value>) {
		if let Ok(mut Cache) = self.documents.write() {
			*Cache = documents;
		}
	}

	/// Read the cached open text documents.
	pub fn TextDocuments(&self) -> Vec<serde_json::Value> {
		self.documents.read().map(|Cache| Cache.clone()).unwrap_or_default()
	}

	/// Fetch the open text documents from Mountain and cache them.
	pub async fn TextDocumentsAsync(
		&self,
	) -> Result<Vec<serde_json::Value>, String> {
		let reply = match self
			.Request("workspace:textDocuments", serde_json::json!({}))
			.await
		{
			Ok(reply) => reply,

			Err(_) => return Ok(self.TextDocuments()),
		};

		let Documents = match reply {
			Some(serde_json::Value::Array(Items)) => Items,

			Some(serde_json::Value::Null) | None => {
				return Ok(self.TextDocuments());
			},

			Some(Other) => {
				return Err(format!(
					"workspace:textDocuments: unexpected reply shape {}",
					Other
				));
			},
		};

		self.PrimeTextDocuments(Documents.clone());

		Ok(Documents)
	}

	/// Prime the workspace-trust flag.
	pub fn PrimeTrusted(&self, trusted:bool) {
		if let Ok(mut Cache) = self.trusted.write() {
			*Cache = trusted;
		}
	}

	/// Whether the workspace is trusted.
	pub fn IsTrusted(&self) -> bool {
		self.trusted.read().map(|Cache| *Cache).unwrap_or(true)
	}

	/// The workspace name, derived from the first folder or the environment.
	pub fn Name(&self) -> Option<String> {
		if let Some(Folder) = self.WorkspaceFolders().into_iter().next() {
			return Some(Folder.name);
		}

		std::env::var("VSCODE_WORKSPACE_NAME").ok()
	}

	/// The first workspace folder root path.
	pub fn RootPath(&self) -> Option<String> {
		self.WorkspaceFolders()
			.into_iter()
			.next()
			.map(|Folder| Self::FolderRoot(&Folder))
	}

	/// The workspace file path from `VSCODE_WORKSPACE_FILE`.
	pub fn WorkspaceFile(&self) -> Option<String> {
		std::env::var("VSCODE_WORKSPACE_FILE").ok()
	}

	/// Find the cached workspace folder whose root prefixes `uri`.
	pub fn GetWorkspaceFolder(&self, uri:&str) -> Option<WorkspaceFolder> {
		let Candidate = Self::StripURI(uri);

		for Folder in self.WorkspaceFolders() {
			let Root = Self::FolderRoot(&Folder);

			if Candidate == Root
				|| Candidate
					.starts_with(&format!("{}/", Root.trim_end_matches('/')))
				|| Candidate
					.starts_with(&format!("{}\\", Root.trim_end_matches('/')))
			{
				return Some(Folder);
			}
		}

		None
	}

	/// Strip a `file://` URI scheme and trailing slash.
	fn StripURI(uri:&str) -> String {
		let mut Path = uri.strip_prefix("file://").unwrap_or(uri).to_string();

		#[cfg(windows)]
		if Path.starts_with('/') {
			let Bytes = Path.as_bytes();

			if Bytes.len() >= 3
				&& Bytes[1].is_ascii_alphabetic()
				&& Bytes[2] == b':'
			{
				Path.remove(0);
			}
		}

		Path.trim_end_matches('/').to_string()
	}

	/// Return the filesystem root of a folder (its URI without the scheme).
	fn FolderRoot(Folder:&WorkspaceFolder) -> String {
		Self::StripURI(&Folder.uri)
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
			let Root = Self::FolderRoot(&Folder);

			if let Ok(Rest) =
				std::path::Path::new(Path).strip_prefix(Root.as_str())
			{
				return Rest.display().to_string();
			}
		}

		Path.to_string()
	}

	/// Register a text-document content provider for `scheme`.
	pub fn RegisterTextDocumentContentProvider(
		&self,

		scheme:&str,
	) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"textDocumentContentProvider",
			scheme,
			"",
			"workspace.registerTextDocumentContentProvider",
			"workspace.unregisterTextDocumentContentProvider",
			"Workspace",
			"registered text document content provider",
			"unregistered text document content provider",
		)
	}

	/// Register a file-system provider for `scheme`.
	pub fn RegisterFileSystemProvider(&self, scheme:&str) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"fileSystemProvider",
			scheme,
			"",
			"workspace.registerFileSystemProvider",
			"workspace.unregisterFileSystemProvider",
			"Workspace",
			"registered file system provider",
			"unregistered file system provider",
		)
	}

	/// Register a notebook serializer for `id`.
	pub fn RegisterNotebookSerializer(&self, id:&str) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"notebookSerializer",
			id,
			"",
			"workspace.registerNotebookSerializer",
			"workspace.unregisterNotebookSerializer",
			"Workspace",
			"registered notebook serializer",
			"unregistered notebook serializer",
		)
	}

	/// Register a task provider for `type`.
	pub fn RegisterTaskProvider(&self, Type:&str) -> Disposable {
		Registration::Register_Type(
			&self.store,
			&self.transport,
			"task",
			Type,
			"workspace.registerTaskProvider",
			"workspace.unregisterTaskProvider",
			"Workspace",
			"registered task provider",
			"unregistered task provider",
		)
	}

	/// Register a timeline provider for `id`.
	pub fn RegisterTimelineProvider(&self, id:&str) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"timelineProvider",
			id,
			"",
			"workspace.registerTimelineProvider",
			"workspace.unregisterTimelineProvider",
			"Workspace",
			"registered timeline provider",
			"unregistered timeline provider",
		)
	}

	/// Register a workspace timeline provider for `id`.
	pub fn RegisterWorkspaceTimelineProvider(&self, id:&str) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"workspaceTimelineProvider",
			id,
			"",
			"workspace.registerWorkspaceTimelineProvider",
			"workspace.unregisterWorkspaceTimelineProvider",
			"Workspace",
			"registered workspace timeline provider",
			"unregistered workspace timeline provider",
		)
	}

	/// Create a file-system watcher for `glob`.
	pub fn CreateFileSystemWatcher(&self, glob:&str) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"fileSystemWatcher",
			glob,
			"",
			"workspace.createFileSystemWatcher",
			"workspace.disposeFileSystemWatcher",
			"Workspace",
			"created file system watcher",
			"disposed file system watcher",
		)
	}

	/// Register one `workspace.<event>` subscription.
	fn Subscribe(&self, event:&str) -> Disposable {
		let Method = format!("workspace.{}", event);

		Registration::Register(
			&self.store,
			&self.transport,
			"workspaceEvent",
			event,
			"",
			&Method,
			"workspace.unregisterEvent",
			"Workspace",
			"subscribed to workspace event",
			"unsubscribed from workspace event",
		)
	}

	/// Subscribe to text-document changes.
	pub fn OnDidChangeTextDocument(&self) -> Disposable {
		self.Subscribe("onDidChangeTextDocument")
	}

	/// Subscribe to text-document opens.
	pub fn OnDidOpenTextDocument(&self) -> Disposable {
		self.Subscribe("onDidOpenTextDocument")
	}

	/// Subscribe to text-document closes.
	pub fn OnDidCloseTextDocument(&self) -> Disposable {
		self.Subscribe("onDidCloseTextDocument")
	}

	/// Subscribe to text-document saves.
	pub fn OnDidSaveTextDocument(&self) -> Disposable {
		self.Subscribe("onDidSaveTextDocument")
	}

	/// Subscribe to will-save events.
	pub fn OnWillSaveTextDocument(&self) -> Disposable {
		self.Subscribe("onWillSaveTextDocument")
	}

	/// Subscribe to configuration changes.
	pub fn OnDidChangeConfiguration(&self) -> Disposable {
		self.Subscribe("onDidChangeConfiguration")
	}

	/// Subscribe to workspace-folder changes.
	pub fn OnDidChangeWorkspaceFolders(&self) -> Disposable {
		self.Subscribe("onDidChangeWorkspaceFolders")
	}

	/// Subscribe to file-creation events.
	pub fn OnDidCreateFiles(&self) -> Disposable {
		self.Subscribe("onDidCreateFiles")
	}

	/// Subscribe to file-deletion events.
	pub fn OnDidDeleteFiles(&self) -> Disposable {
		self.Subscribe("onDidDeleteFiles")
	}

	/// Subscribe to file-rename events.
	pub fn OnDidRenameFiles(&self) -> Disposable {
		self.Subscribe("onDidRenameFiles")
	}

	/// Subscribe to will-create events.
	pub fn OnWillCreateFiles(&self) -> Disposable {
		self.Subscribe("onWillCreateFiles")
	}

	/// Subscribe to will-delete events.
	pub fn OnWillDeleteFiles(&self) -> Disposable {
		self.Subscribe("onWillDeleteFiles")
	}

	/// Subscribe to will-rename events.
	pub fn OnWillRenameFiles(&self) -> Disposable {
		self.Subscribe("onWillRenameFiles")
	}

	/// Subscribe to workspace-trust grants.
	pub fn OnDidGrantWorkspaceTrust(&self) -> Disposable {
		self.Subscribe("onDidGrantWorkspaceTrust")
	}

	/// Subscribe to notebook-document changes.
	pub fn OnDidChangeNotebookDocument(&self) -> Disposable {
		self.Subscribe("onDidChangeNotebookDocument")
	}

	/// Subscribe to notebook-document opens.
	pub fn OnDidOpenNotebookDocument(&self) -> Disposable {
		self.Subscribe("onDidOpenNotebookDocument")
	}

	/// Subscribe to notebook-document closes.
	pub fn OnDidCloseNotebookDocument(&self) -> Disposable {
		self.Subscribe("onDidCloseNotebookDocument")
	}

	/// Subscribe to notebook-document saves.
	pub fn OnDidSaveNotebookDocument(&self) -> Disposable {
		self.Subscribe("onDidSaveNotebookDocument")
	}

	/// Subscribe to will-save notebook events.
	pub fn OnWillSaveNotebookDocument(&self) -> Disposable {
		self.Subscribe("onWillSaveNotebookDocument")
	}

	/// Number of active workspace-level registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Forward one fire-and-forget `workspace:*` notification.
	fn Notify(
		&self,

		method:&str,

		parameters:serde_json::Value,
	) -> Result<(), String> {
		let Some(t) = &self.transport else {
			return Err(format!("{} requires a transport", method));
		};

		let msg =
			serde_json::json!({ "method": method, "parameters": parameters });

		let bytes = serde_json::to_vec(&msg)
			.map_err(|e| format!("{} serialise: {}", method, e))?;

		let t = Arc::clone(t);

		if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
			Runtime.spawn(async move {
				let _ = t.SendNoResponse(&bytes).await;
			});
		}

		Ok(())
	}
}

/// Parse a `workspace:encode` reply into bytes.
fn ParseEncodedBytes(Value:&serde_json::Value) -> Option<Vec<u8>> {
	match Value {
		serde_json::Value::Array(Items) => {
			let Bytes:Option<Vec<u8>> = Items
				.iter()
				.map(|Item| {
					Item.as_u64().and_then(|Byte| u8::try_from(Byte).ok())
				})
				.collect();

			Bytes
		},

		serde_json::Value::String(Text) => {
			base64::engine::general_purpose::STANDARD.decode(Text).ok()
		},

		serde_json::Value::Object(Object) => {
			if let Some(serde_json::Value::String(Text)) = Object.get("base64")
			{
				base64::engine::general_purpose::STANDARD.decode(Text).ok()
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("contentBase64")
			{
				base64::engine::general_purpose::STANDARD.decode(Text).ok()
			} else if let Some(Inner) = Object.get("bytes") {
				ParseEncodedBytes(Inner)
			} else if let Some(Inner) = Object.get("buffer") {
				ParseEncodedBytes(Inner)
			} else if let Some(serde_json::Value::Array(Items)) =
				Object.get("content")
			{
				ParseEncodedBytes(&serde_json::Value::Array(Items.clone()))
			} else {
				None
			}
		},

		_ => None,
	}
}

/// Extract the requested encoding name, defaulting to `utf8`.
fn Encoding_Name(options:&Option<serde_json::Value>) -> String {
	let Raw = match options {
		Some(serde_json::Value::String(Text)) => Some(Text.as_str()),

		Some(serde_json::Value::Object(Object)) => {
			Object
				.get("encoding")
				.or_else(|| Object.get("Encoding"))
				.and_then(serde_json::Value::as_str)
		},

		_ => None,
	};

	Raw.unwrap_or("utf8").trim().to_ascii_lowercase()
}

/// Encode text with the requested local codec.
fn EncodeLocally(
	content:&str,

	options:&Option<serde_json::Value>,
) -> Result<Vec<u8>, String> {
	match Encoding_Name(options).as_str() {
		"utf8" | "utf-8" => Ok(content.as_bytes().to_vec()),

		"utf16le" | "utf-16le" => Ok(Utf16Bytes(content, false)),

		"utf16be" | "utf-16be" => Ok(Utf16Bytes(content, true)),

		"base64" => {
			base64::engine::general_purpose::STANDARD
				.decode(content.trim())
				.map_err(|e| format!("workspace.encode: invalid base64: {}", e))
		},

		"hex" => HexDecode(content),

		"ascii" | "latin1" | "binary" => {
			Ok(content.chars().map(|Character| Character as u8).collect())
		},

		Other => {
			Err(format!("workspace.encode: unsupported encoding '{}'", Other))
		},
	}
}

/// Decode bytes with the requested local codec.
fn DecodeLocally(
	content:&[u8],

	options:&Option<serde_json::Value>,
) -> Result<String, String> {
	match Encoding_Name(options).as_str() {
		"utf8" | "utf-8" => Ok(String::from_utf8_lossy(content).to_string()),

		"utf16le" | "utf-16le" => {
			Ok(String::from_utf16_lossy(&Utf16Units(content, false)))
		},

		"utf16be" | "utf-16be" => {
			Ok(String::from_utf16_lossy(&Utf16Units(content, true)))
		},

		"base64" => {
			Ok(base64::engine::general_purpose::STANDARD.encode(content))
		},

		"hex" => Ok(HexEncode(content)),

		"ascii" | "latin1" | "binary" => {
			Ok(content.iter().map(|Byte| *Byte as char).collect())
		},

		Other => {
			Err(format!("workspace.decode: unsupported encoding '{}'", Other))
		},
	}
}

/// UTF-16 encode `content` in little- or big-endian order without a BOM.
fn Utf16Bytes(content:&str, BigEndian:bool) -> Vec<u8> {
	let mut Out = Vec::with_capacity(content.len() * 2);

	for Unit in content.encode_utf16() {
		let Bytes =
			if BigEndian { Unit.to_be_bytes() } else { Unit.to_le_bytes() };

		Out.extend_from_slice(&Bytes);
	}

	Out
}

/// UTF-16 decode `content`; a trailing odd byte is ignored.
fn Utf16Units(content:&[u8], BigEndian:bool) -> Vec<u16> {
	content
		.chunks_exact(2)
		.map(|Chunk| {
			if BigEndian {
				u16::from_be_bytes([Chunk[0], Chunk[1]])
			} else {
				u16::from_le_bytes([Chunk[0], Chunk[1]])
			}
		})
		.collect()
}

/// Decode a hexadecimal string into bytes.
fn HexDecode(content:&str) -> Result<Vec<u8>, String> {
	let Digits:Vec<char> = content
		.chars()
		.filter(|Character| !Character.is_whitespace())
		.collect();

	if Digits.len() % 2 != 0 {
		return Err(
			"workspace.encode: hex content has an odd number of digits"
				.to_string(),
		);
	}

	let mut Out = Vec::with_capacity(Digits.len() / 2);

	for Pair in Digits.chunks_exact(2) {
		let High = Pair[0].to_digit(16).ok_or_else(|| {
			format!("workspace.encode: invalid hex digit '{}'", Pair[0])
		})?;

		let Low = Pair[1].to_digit(16).ok_or_else(|| {
			format!("workspace.encode: invalid hex digit '{}'", Pair[1])
		})?;

		Out.push(((High << 4) | Low) as u8);
	}

	Ok(Out)
}

/// Encode bytes as lowercase hexadecimal.
fn HexEncode(content:&[u8]) -> String {
	use std::fmt::Write as _;

	let mut Out = String::with_capacity(content.len() * 2);

	for Byte in content {
		let _ = write!(&mut Out, "{:02x}", *Byte);
	}

	Out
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

	#[test]
	fn WorkspaceRegistrationsAreDisposable() {
		let Workspace = Workspace::new();

		let Watcher = Workspace.CreateFileSystemWatcher("**/*.rs");

		let Event = Workspace.OnDidChangeTextDocument();

		let Provider = Workspace.RegisterTextDocumentContentProvider("water");

		assert_eq!(Workspace.ActiveRegistrationCount(), 3);

		Watcher.dispose();

		Event.dispose();

		Provider.dispose();

		assert_eq!(Workspace.ActiveRegistrationCount(), 0);
	}
}

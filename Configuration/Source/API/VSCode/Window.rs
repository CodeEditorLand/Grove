//! # VSCode::Window: the `vscode.window` surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build a
//!   namespace with an optional Mountain transport.
//! - `ShowInformationMessage(<Message>)`, `ShowWarningMessage(<Message>)` and
//!   `ShowErrorMessage(<Message>) -> Result<String, String>`: send
//!   `notification:show` with the positional `[message, severity, actions]`
//!   shape when wired and return the host notification id, or `"OK"` when no
//!   host reply is available.
//! - `ShowQuickPick(<Items>)` / `ShowInputBox(<Prompt>)` round-trip
//!   `quickInput:showQuickPick` / `quickInput:showInputBox`; `ShowSaveDialog` /
//!   `ShowOpenDialog` round-trip `dialog:showSaveDialog` /
//!   `dialog:showOpenDialog`; `ShowWorkspaceFolderPick` and `ShowTextDocument`
//!   round-trip `quickInput:showWorkspaceFolderPick` /
//!   `window:showTextDocument`. Without a transport they return `Ok(None)` /
//!   `Ok(Vec::new())`; when no `window:showTextDocument` or
//!   `window:showNotebookDocument` handler exists, a local editor/notebook
//!   descriptor is returned and the active-editor cache is primed.
//!   `ShowQuickPickItems(<Items>, <Options>)` and
//!   `ShowInputBoxWithOptions(<Prompt>, <Options>)` send the positional
//!   `[items, options]` shape and the merged options object Mountain's
//!   `quickInput:*` handlers read, so item descriptions/details/picked state
//!   and input-box placeholder/password/value/title survive the round-trip.
//! - `CreateOutputChannel(<Name>)`, `CreateWebviewPanel(<ID>, <Title>)`,
//!   `CreateTerminal(<Name>, <Shell>)` and `CreateStatusBarItem(...)`: build
//!   the matching child surface or forward `window:createStatusBarItem`.
//! - `ActiveTextEditor` / `VisibleTextEditors` read the cache primed by
//!   `PrimeActiveTextEditor` / `PrimeVisibleTextEditors` or the `*Async`
//!   fetchers (the async fetchers fall back to that cache when the host has no
//!   `window:*` handler); `State` and `ActiveColorTheme` return the cached host
//!   state primed by `StateAsync` / `ActiveColorThemeAsync` (or the explicit
//!   `PrimeWindowState` / `PrimeActiveColorTheme`). `StateAsync` probes
//!   `nativeHost:isFullScreen` and `nativeHost:isMaximized`;
//!   `ActiveColorThemeAsync` reads `themes:getActive`, falling back to
//!   `nativeHost:getColorScheme`.
//! - `SetStatusBarMessage`, `WithProgress`, `CreateTextEditorDecorationType`,
//!   `CreateQuickPick`, `CreateInputBox`, the `Register*Provider` methods and
//!   the `OnDid*` event registrations forward their notifications and return a
//!   `Disposable` that unregisters on dispose.
//! - `CreateTreeView(<ViewID>) -> Disposable`: registers a tree view and
//!   forwards `window.createTreeView` / `window.disposeTreeView`.
//! - `RegisterCustomEditorProvider(<ViewType>) -> Disposable`: registers a
//!   custom editor provider and forwards `window.registerCustomEditorProvider`
//!   / `window.unregisterCustomEditorProvider`.
//! - `MUST NOT` block on notification sends: they are spawned as background
//!   tasks. Request/response calls await the transport reply.
//! - `ShowMessage(<Severity>, <Message>, <Items>)` sends the positional
//!   `[message, severity, actions]` shape Mountain's `notification:show`
//!   handler reads; the legacy `Show*Message` methods delegate to it.
//!
//! ## Limits
//!
//! - Message notifications never wait for a user response; the returned string
//!   is the host notification id when available, else `"OK"`.
//! - Drops a notification silently when no transport is wired, and discards
//!   serialization failures.
//! - Event registrations forward the subscription to Mountain; live delivery
//!   into a WASM guest is owned by `Host::ExtensionHost` /
//!   `WASM::EventDispatcher`, not by this namespace.
//! - `CreateTreeView` and `RegisterCustomEditorProvider` forward the view id
//!   and the serialized options object; the provider objects themselves are
//!   still not serialized.

use std::sync::{Arc, RwLock};

use serde_json;

use crate::Transport::Strategy::Transport;
use super::{
	Disposable::Disposable,
	OutputChannel::OutputChannel,
	ProviderStore::ProviderStore,
	Registration,
	TerminalNamespace::TerminalNamespace,
	WebviewNamespace::WebviewNamespace,
};

/// Window namespace
#[derive(Debug, Clone)]
pub struct Window {
	/// Transport for forwarding notifications to Mountain
	transport:Option<Arc<Transport>>,

	/// Active window-level registrations (event listeners and providers).
	store:Arc<ProviderStore>,

	/// Cached active editor for the synchronous accessor.
	active_editor:Arc<RwLock<Option<serde_json::Value>>>,

	/// Cached visible editors for the synchronous accessor.
	visible_editors:Arc<RwLock<Vec<serde_json::Value>>>,

	/// Cached window state primed by `StateAsync` or `PrimeWindowState`.
	window_state:Arc<RwLock<serde_json::Value>>,

	/// Cached active color theme primed by `ActiveColorThemeAsync` or
	/// `PrimeActiveColorTheme`.
	color_theme:Arc<RwLock<serde_json::Value>>,
}

impl Window {
	/// Create a new Window instance
	pub fn new() -> Self {
		Self {
			active_editor:Arc::new(RwLock::new(None)),

			color_theme:Arc::new(RwLock::new(serde_json::json!({
				"id": "Default Dark Modern",
				"kind": 2,
				"kindName": "dark",
				"label": "Default Dark Modern",
				"semanticHighlighting": false,
				"type": 2,
			}))),

			store:Arc::new(ProviderStore::default()),

			transport:None,

			visible_editors:Arc::new(RwLock::new(Vec::new())),

			window_state:Arc::new(RwLock::new(serde_json::json!({
				"active": true,
				"focused": true,
				"isFullScreen": false,
				"isMaximized": false,
			}))),
		}
	}

	/// Create a Window instance with a transport for notification forwarding
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			active_editor:Arc::new(RwLock::new(None)),

			color_theme:Arc::new(RwLock::new(serde_json::json!({
				"id": "Default Dark Modern",
				"kind": 2,
				"kindName": "dark",
				"label": "Default Dark Modern",
				"semanticHighlighting": false,
				"type": 2,
			}))),

			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),

			visible_editors:Arc::new(RwLock::new(Vec::new())),

			window_state:Arc::new(RwLock::new(serde_json::json!({
				"active": true,
				"focused": true,
				"isFullScreen": false,
				"isMaximized": false,
			}))),
		}
	}

	/// Show an information message
	pub async fn ShowInformationMessage(
		&self,

		message:String,
	) -> Result<String, String> {
		self.ShowMessage("info", &message, None).await
	}

	/// Show a warning message
	pub async fn ShowWarningMessage(
		&self,

		message:String,
	) -> Result<String, String> {
		self.ShowMessage("warning", &message, None).await
	}

	/// Show an error message
	pub async fn ShowErrorMessage(
		&self,

		message:String,
	) -> Result<String, String> {
		self.ShowMessage("error", &message, None).await
	}

	/// Show a notification with optional action items, sending the positional
	/// `[message, severity, actions]` shape Mountain's `notification:show`
	/// handler reads. The reply is the notification id when the host returned
	/// one, else `"OK"`.
	pub async fn ShowMessage(
		&self,

		severity:&str,

		message:&str,

		items:Option<serde_json::Value>,
	) -> Result<String, String> {
		let Actions = items.unwrap_or_else(|| serde_json::json!([]));

		match self
			.Request(
				"notification:show",
				serde_json::json!([message, severity, Actions]),
			)
			.await?
		{
			Some(serde_json::Value::String(ID)) => Ok(ID),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("id")
					.and_then(serde_json::Value::as_str)
					.unwrap_or("OK")
					.to_string())
			},

			_ => Ok("OK".to_string()),
		}
	}

	/// Send one request over the transport and parse its JSON reply.
	///
	/// Without a transport this returns `Ok(None)` so callers keep their
	/// previous "no UI round-trip" behaviour.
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

	/// Show a quick-pick list and return the selected item, or `None` when no
	/// UI round-trip is available.
	pub async fn ShowQuickPick(
		&self,

		items:Vec<String>,
	) -> Result<Option<String>, String> {
		let Values:Vec<serde_json::Value> =
			items.into_iter().map(serde_json::Value::String).collect();

		match self.ShowQuickPickItems(Values, None).await? {
			Some(serde_json::Value::String(Item)) => Ok(Some(Item)),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("label")
					.or_else(|| Object.get("value"))
					.and_then(serde_json::Value::as_str)
					.map(String::from))
			},

			Some(serde_json::Value::Array(Items)) => {
				Ok(Items.into_iter().find_map(|Item| {
					match Item {
						serde_json::Value::String(Label) => Some(Label),

						serde_json::Value::Object(Object) => {
							Object
								.get("label")
								.or_else(|| Object.get("value"))
								.and_then(serde_json::Value::as_str)
								.map(String::from)
						},

						_ => None,
					}
				}))
			},

			_ => Ok(None),
		}
	}

	/// Show a quick-pick list of item objects and return the selected item.
	///
	/// Sends `quickInput:showQuickPick` with the positional `[items, options]`
	/// shape Mountain's handler reads. A `canPickMany` reply arrives as an
	/// array and is returned unchanged; a single selection arrives as a
	/// string, object or `null`.
	pub async fn ShowQuickPickItems(
		&self,

		items:Vec<serde_json::Value>,

		options:Option<serde_json::Value>,
	) -> Result<Option<serde_json::Value>, String> {
		let Options = options.unwrap_or_else(|| serde_json::json!({}));

		match self
			.Request(
				"quickInput:showQuickPick",
				serde_json::json!([items, Options]),
			)
			.await?
		{
			Some(serde_json::Value::Null) | None => Ok(None),

			Some(Value) => Ok(Some(Value)),
		}
	}

	/// Show an input box and return the entered value, or `None` when no UI
	/// round-trip is available.
	pub async fn ShowInputBox(
		&self,

		prompt:String,
	) -> Result<Option<String>, String> {
		self.ShowInputBoxWithOptions(prompt, None).await
	}

	/// Show an input box with the full VS Code options object.
	///
	/// Sends `quickInput:showInputBox` with one merged options argument
	/// (`prompt` plus `placeholder`, `password`, `value`, `title`), the shape
	/// Mountain's handler reads.
	pub async fn ShowInputBoxWithOptions(
		&self,

		prompt:String,

		options:Option<serde_json::Value>,
	) -> Result<Option<String>, String> {
		let mut Options = match options {
			Some(serde_json::Value::Object(Object)) => Object,

			_ => serde_json::Map::new(),
		};

		let _ = Options.insert("prompt".to_string(), serde_json::json!(prompt));

		match self
			.Request(
				"quickInput:showInputBox",
				serde_json::Value::Object(Options),
			)
			.await?
		{
			Some(serde_json::Value::String(Value)) => Ok(Some(Value)),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("value")
					.or_else(|| Object.get("text"))
					.and_then(serde_json::Value::as_str)
					.map(String::from))
			},

			_ => Ok(None),
		}
	}

	/// Show a save dialog and return the chosen path, or `None` when no UI
	/// round-trip is available.
	pub async fn ShowSaveDialog(
		&self,

		options:serde_json::Value,
	) -> Result<Option<String>, String> {
		match self.Request("dialog:showSaveDialog", options).await? {
			Some(serde_json::Value::String(Path)) => Ok(Some(Path)),

			Some(serde_json::Value::Object(Object)) => {
				if Object
					.get("canceled")
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(false)
				{
					return Ok(None);
				}

				Ok(Object
					.get("path")
					.or_else(|| Object.get("fsPath"))
					.or_else(|| Object.get("filePath"))
					.and_then(serde_json::Value::as_str)
					.map(String::from))
			},

			_ => Ok(None),
		}
	}

	/// Show an open dialog and return the chosen paths, or an empty list when
	/// no UI round-trip is available.
	pub async fn ShowOpenDialog(
		&self,

		options:serde_json::Value,
	) -> Result<Vec<String>, String> {
		match self.Request("dialog:showOpenDialog", options).await? {
			Some(serde_json::Value::Array(Items)) => {
				Ok(Items
					.into_iter()
					.filter_map(|Item| Item.as_str().map(String::from))
					.collect())
			},

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("paths")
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

	/// Show a workspace-folder picker and return the chosen folder.
	pub async fn ShowWorkspaceFolderPick(
		&self,

		options:serde_json::Value,
	) -> Result<Option<serde_json::Value>, String> {
		self.Request(
			"quickInput:showWorkspaceFolderPick",
			serde_json::json!({ "options": options }),
		)
		.await
	}

	/// Open the text document at `uri` and return the editor description.
	pub async fn ShowTextDocument(
		&self,

		uri:String,
	) -> Result<Option<serde_json::Value>, String> {
		if self.transport.is_none() {
			return Ok(None);
		}

		self.ShowTextDocumentWithOptions(uri, None).await
	}

	/// Open the text document at `uri` with editor options.
	///
	/// Sends `window:showTextDocument` with `{ uri, options }`; when the host
	/// has no handler (or no transport is wired) it builds a local editor
	/// descriptor, primes the active-editor cache and returns it.
	pub async fn ShowTextDocumentWithOptions(
		&self,

		uri:String,

		options:Option<serde_json::Value>,
	) -> Result<Option<serde_json::Value>, String> {
		match self
			.Request(
				"window:showTextDocument",
				serde_json::json!({
					"options": options.clone(),
					"uri": uri.clone(),
				}),
			)
			.await
		{
			Ok(Some(Editor)) => {
				self.PrimeActiveTextEditor(Some(Editor.clone()));

				Ok(Some(Editor))
			},

			Ok(None) | Err(_) => {
				let Editor = serde_json::json!({
					"document": { "uri": uri },
					"options": options,
					"uri": uri,
				});

				self.PrimeActiveTextEditor(Some(Editor.clone()));

				Ok(Some(Editor))
			},
		}
	}

	/// Open the notebook document at `uri` and return the editor description.
	pub async fn ShowNotebookDocument(
		&self,

		uri:String,
	) -> Result<Option<serde_json::Value>, String> {
		match self
			.Request(
				"window:showNotebookDocument",
				serde_json::json!({ "uri": uri.clone() }),
			)
			.await
		{
			Ok(Some(Editor)) => Ok(Some(Editor)),

			Ok(None) | Err(_) => {
				Ok(Some(serde_json::json!({
					"notebook": { "uri": uri },
					"uri": uri,
				})))
			},
		}
	}

	/// Forward one `window:withProgress` notification.
	pub fn WithProgress(
		&self,

		options:serde_json::Value,
	) -> Result<(), String> {
		self.Notify(
			"window:withProgress",
			serde_json::json!({ "options": options }),
		);

		Ok(())
	}

	/// Begin a host progress report and return `{ id }`.
	///
	/// Sends `progress:begin` with the positional
	/// `[location, title, cancellable]` shape Mountain's handler reads and
	/// returns the minted progress id. The id is what
	/// `ReportProgress`/`EndProgress` address.
	pub async fn WithProgressAsync(
		&self,

		options:serde_json::Value,
	) -> Result<serde_json::Value, String> {
		let Object = options.as_object();

		let Location = Object
			.and_then(|Object| Object.get("location"))
			.and_then(serde_json::Value::as_str)
			.unwrap_or("notification");

		let Title = Object
			.and_then(|Object| Object.get("title"))
			.and_then(serde_json::Value::as_str)
			.unwrap_or("");

		let Cancellable = Object
			.and_then(|Object| Object.get("cancellable"))
			.and_then(serde_json::Value::as_bool)
			.unwrap_or(false);

		let Reply = self
			.Request(
				"progress:begin",
				serde_json::json!([Location, Title, Cancellable]),
			)
			.await?;

		let ID = match Reply {
			Some(serde_json::Value::String(ID)) => ID,

			Some(serde_json::Value::Object(Object)) => {
				Object
					.get("id")
					.and_then(serde_json::Value::as_str)
					.map(String::from)
					.unwrap_or_else(|| {
						format!("progress-{}", uuid::Uuid::new_v4())
					})
			},

			_ => format!("progress-{}", uuid::Uuid::new_v4()),
		};

		Ok(serde_json::json!({
			"cancellable": Cancellable,
			"id": ID,
			"location": Location,
			"title": Title,
		}))
	}

	/// Report progress for a progress id (`progress:report`).
	pub fn ReportProgress(
		&self,

		id:&str,

		increment:Option<f64>,

		message:Option<String>,
	) -> Result<(), String> {
		self.Notify(
			"progress:report",
			serde_json::json!([
				id,
				increment.unwrap_or(0.0),
				message.unwrap_or_default(),
			]),
		);

		Ok(())
	}

	/// End a progress id (`progress:end`).
	pub fn EndProgress(&self, id:&str) -> Result<(), String> {
		self.Notify("progress:end", serde_json::json!([id]));

		Ok(())
	}

	/// Show a status-bar message and return a disposable that clears it.
	pub fn SetStatusBarMessage(
		&self,

		text:&str,

		timeout_ms:Option<u64>,
	) -> Disposable {
		self.Notify(
			"window:setStatusBarMessage",
			serde_json::json!({ "text": text, "timeout": timeout_ms }),
		);

		let transport = self.transport.clone();

		let text = text.to_string();

		Disposable::WithCallback(Box::new(move || {
			if let Some(Transport) = &transport {
				Self::Send(
					Transport,
					"window:clearStatusBarMessage",
					serde_json::json!({ "text": text }),
				);
			}
		}))
	}

	/// Create a status-bar item, forwarding the request when wired.
	pub async fn CreateStatusBarItem(
		&self,

		alignment:Option<String>,

		priority:Option<f64>,
	) -> Result<serde_json::Value, String> {
		let reply = self
			.Request(
				"window:createStatusBarItem",
				serde_json::json!({
					"alignment": alignment.clone(),
					"priority": priority,
				}),
			)
			.await?;

		Ok(reply.unwrap_or_else(|| {
			serde_json::json!({
				"alignment": alignment.unwrap_or_else(|| "left".to_string()),
				"id": format!("status-{}", uuid::Uuid::new_v4()),
				"priority": priority,
			})
		}))
	}

	/// Create and show a new output channel
	pub fn CreateOutputChannel(&self, name:String) -> OutputChannel {
		match &self.transport {
			Some(t) => OutputChannel::NewWithTransport(name, Arc::clone(t)),

			None => OutputChannel::new(name),
		}
	}

	/// Create a webview panel through the webview namespace.
	pub fn CreateWebviewPanel(&self, id:&str, title:&str) -> Disposable {
		match &self.transport {
			Some(t) => {
				WebviewNamespace::NewWithTransport(Arc::clone(t))
					.CreateWebviewPanel(id, title)
			},

			None => WebviewNamespace::new().CreateWebviewPanel(id, title),
		}
	}

	/// Create a terminal through the terminal namespace.
	pub fn CreateTerminal(&self, name:&str, shell:&str) -> Disposable {
		match &self.transport {
			Some(t) => {
				TerminalNamespace::NewWithTransport(Arc::clone(t))
					.CreateTerminal(name, shell)
			},

			None => TerminalNamespace::new().CreateTerminal(name, shell),
		}
	}

	/// Register a webview view provider for `view_id`.
	pub fn RegisterWebviewViewProvider(&self, view_id:&str) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"webviewView",
			view_id,
			"",
			"window.registerWebviewViewProvider",
			"window.unregisterWebviewViewProvider",
			"Window",
			"registered webview view provider",
			"unregistered webview view provider",
		)
	}

	/// Register a webview panel serializer for `view_type`.
	pub fn RegisterWebviewPanelSerializer(&self, view_type:&str) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"webviewSerializer",
			view_type,
			"",
			"window.registerWebviewPanelSerializer",
			"window.unregisterWebviewPanelSerializer",
			"Window",
			"registered webview panel serializer",
			"unregistered webview panel serializer",
		)
	}

	/// Register a URI handler.
	pub fn RegisterUriHandler(&self, handle:&str) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"uriHandler",
			handle,
			"",
			"window.registerUriHandler",
			"window.unregisterUriHandler",
			"Window",
			"registered uri handler",
			"unregistered uri handler",
		)
	}

	/// Register a tree data provider for `view_id`.
	pub fn RegisterTreeDataProvider(&self, view_id:&str) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"treeDataProvider",
			view_id,
			"",
			"window.registerTreeDataProvider",
			"window.unregisterTreeDataProvider",
			"Window",
			"registered tree data provider",
			"unregistered tree data provider",
		)
	}

	/// Create a tree view for `view_id`.
	pub fn CreateTreeView(&self, view_id:&str) -> Disposable {
		self.CreateTreeViewWithOptions(view_id, serde_json::Value::Null)
	}

	/// Create a tree view for `view_id` and serialize its options as the
	/// registration label so the host can apply `showCollapseAll`,
	/// `canSelectMany`, `dragAndDropController` flags and the like.
	pub fn CreateTreeViewWithOptions(
		&self,

		view_id:&str,

		options:serde_json::Value,
	) -> Disposable {
		let Label =
			if options.is_null() { String::new() } else { options.to_string() };

		Registration::Register(
			&self.store,
			&self.transport,
			"treeView",
			view_id,
			&Label,
			"window.createTreeView",
			"window.disposeTreeView",
			"Window",
			"created tree view",
			"disposed tree view",
		)
	}

	/// Register a custom editor provider for `view_type`.
	pub fn RegisterCustomEditorProvider(&self, view_type:&str) -> Disposable {
		self.RegisterCustomEditorProviderWithOptions(
			view_type,
			serde_json::Value::Null,
		)
	}

	/// Register a custom editor provider for `view_type` and serialize its
	/// options (`webviewOptions`, `supportsMultipleEditorsPerDocument`) as the
	/// registration label.
	pub fn RegisterCustomEditorProviderWithOptions(
		&self,

		view_type:&str,

		options:serde_json::Value,
	) -> Disposable {
		let Label =
			if options.is_null() { String::new() } else { options.to_string() };

		Registration::Register(
			&self.store,
			&self.transport,
			"customEditorProvider",
			view_type,
			&Label,
			"window.registerCustomEditorProvider",
			"window.unregisterCustomEditorProvider",
			"Window",
			"registered custom editor provider",
			"unregistered custom editor provider",
		)
	}

	/// Register a file decoration provider.
	pub fn RegisterFileDecorationProvider(&self, id:&str) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"fileDecorationProvider",
			id,
			"",
			"window.registerFileDecorationProvider",
			"window.unregisterFileDecorationProvider",
			"Window",
			"registered file decoration provider",
			"unregistered file decoration provider",
		)
	}

	/// Register a text-editor decoration type.
	pub fn CreateTextEditorDecorationType(&self, id:&str) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"textEditorDecorationType",
			id,
			"",
			"window.createTextEditorDecorationType",
			"window.disposeTextEditorDecorationType",
			"Window",
			"created text editor decoration type",
			"disposed text editor decoration type",
		)
	}

	/// Register a quick-pick input surface.
	pub fn CreateQuickPick(&self) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"quickPick",
			"quickPick",
			"",
			"window.createQuickPick",
			"window.disposeQuickPick",
			"Window",
			"created quick pick",
			"disposed quick pick",
		)
	}

	/// Register an input-box surface.
	pub fn CreateInputBox(&self) -> Disposable {
		Registration::Register(
			&self.store,
			&self.transport,
			"inputBox",
			"inputBox",
			"",
			"window.createInputBox",
			"window.disposeInputBox",
			"Window",
			"created input box",
			"disposed input box",
		)
	}

	/// Register one `window.<event>` subscription.
	fn Subscribe(&self, event:&str) -> Disposable {
		let Method = format!("window.{}", event);

		Registration::Register(
			&self.store,
			&self.transport,
			"windowEvent",
			event,
			"",
			&Method,
			"window.unregisterEvent",
			"Window",
			"subscribed to window event",
			"unsubscribed from window event",
		)
	}

	/// Subscribe to active text-editor changes.
	pub fn OnDidChangeActiveTextEditor(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveTextEditor")
	}

	/// Subscribe to visible text-editor changes.
	pub fn OnDidChangeVisibleTextEditors(&self) -> Disposable {
		self.Subscribe("onDidChangeVisibleTextEditors")
	}

	/// Subscribe to text-editor selection changes.
	pub fn OnDidChangeTextEditorSelection(&self) -> Disposable {
		self.Subscribe("onDidChangeTextEditorSelection")
	}

	/// Subscribe to text-editor visible-range changes.
	pub fn OnDidChangeTextEditorVisibleRanges(&self) -> Disposable {
		self.Subscribe("onDidChangeTextEditorVisibleRanges")
	}

	/// Subscribe to text-editor option changes.
	pub fn OnDidChangeTextEditorOptions(&self) -> Disposable {
		self.Subscribe("onDidChangeTextEditorOptions")
	}

	/// Subscribe to text-editor view-column changes.
	pub fn OnDidChangeTextEditorViewColumn(&self) -> Disposable {
		self.Subscribe("onDidChangeTextEditorViewColumn")
	}

	/// Subscribe to window state changes.
	pub fn OnDidChangeWindowState(&self) -> Disposable {
		self.Subscribe("onDidChangeWindowState")
	}

	/// Subscribe to active color-theme changes.
	pub fn OnDidChangeActiveColorTheme(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveColorTheme")
	}

	/// Subscribe to active terminal changes.
	pub fn OnDidChangeActiveTerminal(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveTerminal")
	}

	/// Subscribe to terminal-open events.
	pub fn OnDidOpenTerminal(&self) -> Disposable {
		self.Subscribe("onDidOpenTerminal")
	}

	/// Subscribe to terminal-close events.
	pub fn OnDidCloseTerminal(&self) -> Disposable {
		self.Subscribe("onDidCloseTerminal")
	}

	/// Subscribe to terminal state changes.
	pub fn OnDidChangeTerminalState(&self) -> Disposable {
		self.Subscribe("onDidChangeTerminalState")
	}

	/// Subscribe to terminal shell-integration changes.
	pub fn OnDidChangeTerminalShellIntegration(&self) -> Disposable {
		self.Subscribe("onDidChangeTerminalShellIntegration")
	}

	/// Subscribe to terminal shell-execution starts.
	pub fn OnDidStartTerminalShellExecution(&self) -> Disposable {
		self.Subscribe("onDidStartTerminalShellExecution")
	}

	/// Subscribe to terminal shell-execution ends.
	pub fn OnDidEndTerminalShellExecution(&self) -> Disposable {
		self.Subscribe("onDidEndTerminalShellExecution")
	}

	/// Subscribe to active notebook-editor changes.
	pub fn OnDidChangeActiveNotebookEditor(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveNotebookEditor")
	}

	/// Subscribe to visible notebook-editor changes.
	pub fn OnDidChangeVisibleNotebookEditors(&self) -> Disposable {
		self.Subscribe("onDidChangeVisibleNotebookEditors")
	}

	/// Subscribe to notebook-editor selection changes.
	pub fn OnDidChangeNotebookEditorSelection(&self) -> Disposable {
		self.Subscribe("onDidChangeNotebookEditorSelection")
	}

	/// Subscribe to notebook-editor visible-range changes.
	pub fn OnDidChangeNotebookEditorVisibleRanges(&self) -> Disposable {
		self.Subscribe("onDidChangeNotebookEditorVisibleRanges")
	}

	/// Prime the cached active editor.
	pub fn PrimeActiveTextEditor(&self, editor:Option<serde_json::Value>) {
		if let Ok(mut Cache) = self.active_editor.write() {
			*Cache = editor;
		}
	}

	/// Read the cached active editor.
	pub fn ActiveTextEditor(&self) -> Option<serde_json::Value> {
		self.active_editor.read().ok().and_then(|Cache| Cache.clone())
	}

	/// Fetch the active editor from Mountain and cache it.
	pub async fn ActiveTextEditorAsync(
		&self,
	) -> Result<Option<serde_json::Value>, String> {
		let reply = match self
			.Request("window:activeTextEditor", serde_json::json!({}))
			.await
		{
			Ok(reply) => reply,

			Err(_) => return Ok(self.ActiveTextEditor()),
		};

		self.PrimeActiveTextEditor(reply.clone());

		Ok(reply)
	}

	/// Prime the cached visible editors.
	pub fn PrimeVisibleTextEditors(&self, editors:Vec<serde_json::Value>) {
		if let Ok(mut Cache) = self.visible_editors.write() {
			*Cache = editors;
		}
	}

	/// Read the cached visible editors.
	pub fn VisibleTextEditors(&self) -> Vec<serde_json::Value> {
		self.visible_editors
			.read()
			.map(|Cache| Cache.clone())
			.unwrap_or_default()
	}

	/// Fetch the visible editors from Mountain and cache them.
	pub async fn VisibleTextEditorsAsync(
		&self,
	) -> Result<Vec<serde_json::Value>, String> {
		let reply = match self
			.Request("window:visibleTextEditors", serde_json::json!({}))
			.await
		{
			Ok(reply) => reply,

			Err(_) => return Ok(self.VisibleTextEditors()),
		};

		let Editors = match reply {
			Some(serde_json::Value::Array(Items)) => Items,

			Some(serde_json::Value::Null) | None => {
				return Ok(self.VisibleTextEditors());
			},

			Some(Other) => {
				return Err(format!(
					"window:visibleTextEditors: unexpected reply shape {}",
					Other
				));
			},
		};

		self.PrimeVisibleTextEditors(Editors.clone());

		Ok(Editors)
	}

	/// Current window state.
	pub fn State(&self) -> serde_json::Value {
		self.window_state.read().map(|Cache| Cache.clone()).unwrap_or_else(
			|_| {
				serde_json::json!({
					"active": true,
					"focused": true,
					"isFullScreen": false,
					"isMaximized": false,
				})
			},
		)
	}

	/// Current active color theme.
	pub fn ActiveColorTheme(&self) -> serde_json::Value {
		self.color_theme.read().map(|Cache| Cache.clone()).unwrap_or_else(
			|_| {
				serde_json::json!({
					"id": "Default Dark Modern",
					"kind": 2,
					"kindName": "dark",
					"label": "Default Dark Modern",
					"semanticHighlighting": false,
					"type": 2,
				})
			},
		)
	}

	/// Prime the cached window state.
	pub fn PrimeWindowState(&self, state:serde_json::Value) {
		if let Ok(mut Cache) = self.window_state.write() {
			*Cache = state;
		}
	}

	/// Fetch window state from the native host and cache it.
	///
	/// Probes `nativeHost:isFullScreen` and `nativeHost:isMaximized`; a
	/// missing reply leaves the corresponding flag `false`.
	pub async fn StateAsync(&self) -> Result<serde_json::Value, String> {
		let FullScreen = self
			.Request("nativeHost:isFullScreen", serde_json::json!({}))
			.await?;

		let Maximized = self
			.Request("nativeHost:isMaximized", serde_json::json!({}))
			.await?;

		let State = serde_json::json!({
			"active": true,
			"focused": true,
			"isFullScreen": FullScreen
				.and_then(|Value| Value.as_bool())
				.unwrap_or(false),
			"isMaximized": Maximized
				.and_then(|Value| Value.as_bool())
				.unwrap_or(false),
		});

		self.PrimeWindowState(State.clone());

		Ok(State)
	}

	/// Prime the cached active color theme.
	pub fn PrimeActiveColorTheme(&self, theme:serde_json::Value) {
		if let Ok(mut Cache) = self.color_theme.write() {
			*Cache = theme;
		}
	}

	/// Fetch the active color theme from the host and cache it.
	///
	/// Reads `themes:getActive` (`{ id, kind, label, type }`); when that is
	/// unavailable it falls back to `nativeHost:getColorScheme`
	/// (`{ dark, highContrast }`). Both replies are normalised to the
	/// `{ id, kind, kindName, label, semanticHighlighting, type }` shape.
	pub async fn ActiveColorThemeAsync(
		&self,
	) -> Result<serde_json::Value, String> {
		let Reply =
			self.Request("themes:getActive", serde_json::json!({})).await;

		let Theme = match Reply {
			Ok(Some(Value)) if Value.is_object() => {
				let Object = Value.as_object();

				let KindName = Object
					.and_then(|Object| Object.get("kind"))
					.and_then(serde_json::Value::as_str)
					.unwrap_or("dark")
					.to_string();

				let TypeNum = Object
					.and_then(|Object| Object.get("type"))
					.and_then(serde_json::Value::as_u64)
					.unwrap_or_else(|| {
						match KindName.as_str() {
							"light" => 1,
							"highContrast" => 3,
							"highContrastLight" => 4,
							_ => 2,
						}
					});

				let ID = Object
					.and_then(|Object| Object.get("id"))
					.and_then(serde_json::Value::as_str)
					.unwrap_or("Default Dark Modern")
					.to_string();

				let Label = Object
					.and_then(|Object| Object.get("label"))
					.and_then(serde_json::Value::as_str)
					.unwrap_or(ID.as_str())
					.to_string();

				serde_json::json!({
					"id": ID,
					"kind": TypeNum,
					"kindName": KindName,
					"label": Label,
					"semanticHighlighting": Object
						.and_then(|Object| Object.get("semanticHighlighting"))
						.and_then(serde_json::Value::as_bool)
						.unwrap_or(false),
					"type": TypeNum,
				})
			},

			_ => {
				let Scheme = self
					.Request("nativeHost:getColorScheme", serde_json::json!({}))
					.await?;

				let Object =
					Scheme.as_ref().and_then(serde_json::Value::as_object);

				let Dark = Object
					.and_then(|Object| Object.get("dark"))
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(true);

				let HighContrast = Object
					.and_then(|Object| Object.get("highContrast"))
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(false);

				let (KindName, TypeNum) = if HighContrast {
					("highContrast", 3)
				} else if Dark {
					("dark", 2)
				} else {
					("light", 1)
				};

				serde_json::json!({
					"id": "Default Dark Modern",
					"kind": TypeNum,
					"kindName": KindName,
					"label": "Default Dark Modern",
					"semanticHighlighting": false,
					"type": TypeNum,
				})
			},
		};

		self.PrimeActiveColorTheme(Theme.clone());

		Ok(Theme)
	}

	/// Number of active window-level registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Forward one notification without blocking the caller.
	fn Notify(&self, method:&str, parameters:serde_json::Value) {
		if let Some(t) = &self.transport {
			Self::Send(t, method, parameters);
		}
	}

	/// Spawn one fire-and-forget notification.
	fn Send(
		transport:&Arc<Transport>,

		method:&str,

		parameters:serde_json::Value,
	) {
		let msg =
			serde_json::json!({ "method": method, "parameters": parameters });

		if let Ok(bytes) = serde_json::to_vec(&msg) {
			let t = Arc::clone(transport);

			if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
				Runtime.spawn(async move {
					let _ = t.SendNoResponse(&bytes).await;
				});
			}
		}
	}
}

impl Default for Window {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[tokio::test]
	async fn ShowQuickPickAndInputBoxReturnNoneWithoutTransport() {
		let Window = Window::new();

		assert_eq!(
			Window.ShowQuickPick(vec!["one".to_string()]).await,
			Ok(None)
		);

		assert_eq!(Window.ShowInputBox("Prompt".to_string()).await, Ok(None));

		assert_eq!(
			Window.ShowSaveDialog(serde_json::json!({})).await,
			Ok(None)
		);

		assert_eq!(
			Window.ShowOpenDialog(serde_json::json!({})).await,
			Ok(Vec::new())
		);

		assert_eq!(
			Window.ShowTextDocument("file:///tmp/water".to_string()).await,
			Ok(None)
		);
	}

	#[test]
	fn StatusBarMessageAndRegistrationsAreDisposable() {
		let Window = Window::new();

		let Status = Window.SetStatusBarMessage("Ready", Some(1000));

		let View = Window.RegisterWebviewViewProvider("water.view");

		let Event = Window.OnDidChangeActiveTextEditor();

		assert_eq!(Window.ActiveRegistrationCount(), 2);

		View.dispose();

		Event.dispose();

		Status.dispose();

		assert_eq!(Window.ActiveRegistrationCount(), 0);
	}
}

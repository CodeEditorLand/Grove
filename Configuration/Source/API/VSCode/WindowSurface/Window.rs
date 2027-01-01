//! # VSCode::WindowSurface::Window: the `vscode.window` surface
//!
//! ## Contract
//!
//! - `Methods::Core::Construction::New::new() -> Self` /
//!   `Methods::Core::Construction::NewWithTransport::NewWithTransport(<Transport>)
//!   -> Self`: build a namespace with an optional Mountain transport.
//! - `Methods::Messages::Notifications::{ShowInformationMessage,
//!   ShowWarningMessage, ShowErrorMessage}(<Message>) -> Result<String,
//!   String>`: send `notification:show` with the positional `[message,
//!   severity, actions]` shape when wired and return the host notification id,
//!   or `"OK"` when no host reply is available.
//! - `Methods::Prompts::QuickInput::ShowQuickPick(<Items>)` /
//!   `ShowInputBox(<Prompt>)` round-trip `quickInput:showQuickPick` /
//!   `quickInput:showInputBox`; `Methods::Prompts::Dialogs::ShowSaveDialog` /
//!   `ShowOpenDialog` round-trip `dialog:showSaveDialog` /
//!   `dialog:showOpenDialog`;
//!   `Methods::Prompts::QuickInput::ShowWorkspaceFolderPick` and
//!   `Methods::Documents::ShowTextDocument` round-trip
//!   `quickInput:showWorkspaceFolderPick` / `window:showTextDocument`. Without
//!   a transport they return `Ok(None)` / `Ok(Vec::new())`; when no
//!   `window:showTextDocument` or `window:showNotebookDocument` handler exists,
//!   a local editor/notebook descriptor is returned and the active-editor cache
//!   is primed. `ShowQuickPickItems(<Items>, <Options>)` and
//!   `ShowInputBoxWithOptions(<Prompt>, <Options>)` send the positional
//!   `[items, options]` shape and the merged options object Mountain's
//!   `quickInput:*` handlers read, so item descriptions/details/picked state
//!   and input-box placeholder/password/value/title survive the round-trip.
//! - `Methods::Surfaces::{CreateOutputChannel, CreateWebviewPanel,
//!   CreateTerminal}` and `Methods::Messages::Status::CreateStatusBarItem`:
//!   build the matching child surface or forward `window:createStatusBarItem`.
//! - `Methods::State::Cache::{ActiveTextEditor, VisibleTextEditors}` read the
//!   cache primed by `PrimeActiveTextEditor` / `PrimeVisibleTextEditors` or the
//!   `*Async` fetchers (the async fetchers fall back to that cache when the
//!   host has no `window:*` handler); `Methods::State::WindowState::{State,
//!   ActiveColorTheme}` return the cached host state primed by `StateAsync` /
//!   `ActiveColorThemeAsync` (or the explicit `PrimeWindowState` /
//!   `PrimeActiveColorTheme`). `StateAsync` probes `nativeHost:isFullScreen`
//!   and `nativeHost:isMaximized`; `ActiveColorThemeAsync` reads
//!   `themes:getActive`, falling back to `nativeHost:getColorScheme`.
//! - `Methods::Messages::Status::SetStatusBarMessage`,
//!   `Methods::Messages::Progress::WithProgress`,
//!   `Methods::Surfaces::{CreateTextEditorDecorationType, CreateQuickPick,
//!   CreateInputBox}`, the `Methods::Registration::Register*Provider` methods
//!   and the `Methods::Events::*::OnDid*` event registrations forward their
//!   notifications and return a `Disposable` that unregisters on dispose.
//! - `Methods::Surfaces::CreateTreeView(<ViewID>) -> Disposable`: registers a
//!   tree view and forwards `window.createTreeView` / `window.disposeTreeView`.
//! - `Methods::Registration::RegisterCustomEditorProvider(<ViewType>) ->
//!   Disposable`: registers a custom editor provider and forwards
//!   `window.registerCustomEditorProvider` /
//!   `window.unregisterCustomEditorProvider`.
//! - `MUST NOT` block on notification sends: they are spawned as background
//!   tasks. Request/response calls await the transport reply.
//! - `Methods::Messages::Notifications::ShowMessage(<Severity>, <Message>,
//!   <Items>)` sends the positional `[message, severity, actions]` shape
//!   Mountain's `notification:show` handler reads; the legacy `Show*Message`
//!   methods delegate to it.
//!
//! ## Limits
//!
//! - Message notifications never wait for a user response; the returned string
//!   is the host notification id when available, else `"OK"`.
//! - Drops a notification silently when no transport is wired, and discards
//!   serialization failures.
//! - Event registrations forward the subscription to Mountain; live delivery
//!   into a WASM guest is owned by `Host::Extension::ExtensionHost` /
//!   `WASM::Bridge::EventDispatcher`, not by this namespace.
//! - `CreateTreeView` and `RegisterCustomEditorProvider` forward the view id
//!   and the serialized options object; the provider objects themselves are
//!   still not serialized.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Methods`: `Core` (`Construction`, `Transport`), `Documents`, `Events`
//!   (`Editor`, `General`, `Notebook`, `Subscribe`, `Terminal`), `Messages`
//!   (`Notifications`, `Progress`, `Status`), `Prompts` (`Dialogs`,
//!   `QuickInput`), `Registration`, `State` (`Cache`, `Registry`,
//!   `WindowState`), `Surfaces`.
//! - `Default`: the `Default` impl.
//! - `Test`: the window tests.

pub mod Default;

pub mod Methods;

#[cfg(test)]
mod Test;

/// Window namespace
#[derive(Debug, Clone)]
pub struct WindowSurfaceWindow {

	/// Transport for forwarding notifications to Mountain
	pub(in crate::API::VSCode::WindowSurface::Window) transport:
		Option<Arc<Transport>>,

	/// Active window-level registrations (event listeners and providers).
	pub(in crate::API::VSCode::WindowSurface::Window) store:Arc<ProviderStore>,

	/// Cached active editor for the synchronous accessor.
	pub(in crate::API::VSCode::WindowSurface::Window) active_editor:
		Arc<RwLock<Option<serde_json::Value>>>,

	/// Cached visible editors for the synchronous accessor.
	pub(in crate::API::VSCode::WindowSurface::Window) visible_editors:
		Arc<RwLock<Vec<serde_json::Value>>>,

	/// Cached window state primed by `StateAsync` or `PrimeWindowState`.
	pub(in crate::API::VSCode::WindowSurface::Window) window_state:
		Arc<RwLock<serde_json::Value>>,

	/// Cached active color theme primed by `ActiveColorThemeAsync` or
	/// `PrimeActiveColorTheme`.
	pub(in crate::API::VSCode::WindowSurface::Window) color_theme:
		Arc<RwLock<serde_json::Value>>,
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		WindowSurface::{
			OutputChannel::WindowSurfaceOutputChannel as OutputChannel,
			TerminalNamespace::WindowSurfaceTerminalNamespace as TerminalNamespace,
			WebviewNamespace::WindowSurfaceWebviewNamespace as WebviewNamespace,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};

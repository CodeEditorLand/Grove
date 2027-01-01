//! # VSCode::WorkspaceSurface::Workspace: the `vscode.workspace` surface
//!
//! ## Contract
//!
//! - `Methods::Construction::{New, NewWithTransport}`: build a namespace with
//!   an optional Mountain transport.
//! - `Methods::State::Folders::WorkspaceFolders() -> Vec<WorkspaceFolder>`:
//!   returns the cached folders (empty until `WorkspaceFoldersAsync` or `Prime`
//!   fills them).
//! - `WorkspaceFoldersAsync() -> Vec<WorkspaceFolder>`: sends
//!   `workspaces:getFolders`, stores the parsed folders in the cache and
//!   returns them; an empty list on missing transport, serialization, transport
//!   or parse failure.
//! - `Prime(<Folders>)`: stores folders in the cache for the sync accessor.
//! - `Methods::State::Registry::GetConfiguration(<Section>) ->
//!   WorkspaceConfiguration`: returns a configuration handle sharing the
//!   transport.
//! - `fs`: the `workspace.fs` namespace sharing the transport; see
//!   `WorkspaceFS` for the read/write/stat/directory/delete/rename/copy
//!   contract.
//! - `Methods::Content::Encoding::{Encode(<Content>, <Options>) ->
//!   Result<Vec<u8>, String>, Decode(<Content>, <Options>) -> Result<String,
//!   String>}`: round-trip `workspace:encode` / `workspace:decode` when a
//!   transport is wired and fall back to a full local codec when no transport
//!   or no usable reply exists. The local codec honours `utf8`, `utf16le`,
//!   `utf16be`, `base64`, `hex`, `ascii`, `latin1` and `binary` (read from an
//!   `encoding` string in the options object or a bare string option); an
//!   unknown encoding is an explicit error, never a silent UTF-8 fallback.
//! - `Methods::Content::Edits::FindFiles(<Include>, <Exclude>) ->
//!   Result<Vec<String>, String>`: sends `workspace:findFiles` and parses the
//!   file list; an empty list when no transport is wired or the reply is not a
//!   list.
//! - `Methods::Content::Documents::OpenTextDocument(<URI>) ->
//!   Result<Option<String>, String>`: sends `workspace:openTextDocument` and
//!   parses the returned URI; when the host has no handler it checks the cached
//!   documents and `file:stat` (through `workspace.fs`) before answering
//!   `None`.
//! - `Methods::Path::AsRelativePath(<Path>) -> String`: returns `Path` relative
//!   to the first cached workspace folder root that prefixes it, else `Path`
//!   unchanged.
//! - `Methods::Content::Edits::{ApplyEdit, Save, SaveAll, SaveAs}`,
//!   `Methods::Content::Documents::OpenNotebookDocument` and
//!   `Methods::State::Folders::UpdateWorkspaceFolders`: forward their matching
//!   `workspace:*` request to Mountain; `Save`/`SaveAll` are notifications that
//!   also mark matching cached documents clean, `ApplyEdit` reports an explicit
//!   `error` field when the host has no handler, `SaveAs` falls back to saving
//!   the cached document under the same URI, `OpenNotebookDocument` falls back
//!   to a local `{ uri }` descriptor and `UpdateWorkspaceFolders` applies the
//!   start/delete/added delta to the local folder cache when the host has no
//!   handler.
//! - `Methods::Content::Documents::{TextDocuments}` and
//!   `Methods::State::Registry::ActiveRegistrationCount` read the cache /
//!   provider store; `PrimeTextDocuments` fills the document cache.
//! - `GetWorkspaceFolder`, `Name`, `RootPath`, `WorkspaceFile` and `IsTrusted`
//!   derive their answers from the folder cache or the environment.
//! - `Methods::State::Registration::Register*` and `Methods::Events::*::OnDid*`
//!   methods insert into the namespace's provider store, forward the
//!   registration to Mountain when wired, and return a `Disposable` that
//!   removes and forwards the unregistration.
//! - `MUST` return an empty list rather than an error when a folder query fails
//!   (mechanism: `G!` default and `match` on `send`).
//!
//! ## Limits
//!
//! - `WorkspaceFolders` reads only the cache; call `WorkspaceFoldersAsync` or
//!   `Prime` first for live data.
//! - Logs transport errors without surfacing them.
//! - Event subscriptions forward registration only; live delivery into a WASM
//!   guest is owned by `Host::Extension::ExtensionHost` /
//!   `WASM::Bridge::EventDispatcher`, not by this namespace.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Methods`: `Construction`, `Content`, `Events`, `Path`, `State`.
//! - `Support`: `Encoding` codecs.
//! - `Test`: the workspace tests.
//! - `WorkspaceFolder`: the folder entry struct.

pub mod Methods;

pub mod Support;

#[cfg(test)]
mod Test;

pub mod WorkspaceFolder;

/// Workspace namespace
#[derive(Debug, Clone)]
pub struct WorkspaceSurfaceWorkspace {

	/// Optional transport to Mountain for configuration calls.
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) transport:
		Option<Arc<Transport>>,

	/// Cached workspace folders for the synchronous accessor.
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) folders:
		Arc<RwLock<Vec<WorkspaceFolder::WorkspaceWorkspaceFolder>>>,

	/// Active workspace-level registrations (providers and event listeners).
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) store:
		Arc<ProviderStore>,

	/// The `workspace.fs` namespace sharing this workspace's transport.
	pub fs:Arc<WorkspaceFS>,

	/// Cached open text documents for the synchronous accessor.
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) documents:
		Arc<RwLock<Vec<serde_json::Value>>>,

	/// Cached workspace-trust flag.
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) trusted:
		Arc<RwLock<bool>>,
}

use std::sync::{Arc, RwLock};

use base64::Engine;

use serde::{Deserialize, Serialize};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		WorkspaceSurface::{
			WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration as WorkspaceConfiguration,
			WorkspaceFS::WorkspaceSurfaceWorkspaceFS as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};

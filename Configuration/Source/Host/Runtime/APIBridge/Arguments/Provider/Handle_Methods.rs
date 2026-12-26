//! # Host::Runtime::APIBridge::Arguments::Provider::Handle_Methods: The guest-facing method names of one handle type mapped to the per-object
//!
//! ## Contract
//!
//! - The guest-facing method names of one handle type mapped to the per-object.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// The guest-facing method names of one handle type mapped to the per-object
/// built-in names that implement them (each built-in takes the bridge handle as
/// its first argument). Empty for handle types without per-object built-ins.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Method:&str,
) -> serde_json::Value {

	let (Prefix, Methods):(&str, &[(&str, &str)]) = match Method {
		"window.createOutputChannel" => {
			(
				"window.outputChannel",

				&[
					("append", "append"),

					("appendLine", "appendLine"),

					("show", "show"),

					("hide", "hide"),

					("clear", "clear"),

					("dispose", "dispose"),
				],
			)
		},

		"window.createTerminal" => {
			(
				"window.terminal",

				&[
					("sendText", "sendText"),

					("show", "show"),

					("hide", "hide"),

					("dispose", "dispose"),
				],
			)
		},

		"window.createWebviewPanel" => {
			(
				"window.webviewPanel",

				&[
					("postMessage", "postMessage"),

					("reveal", "reveal"),

					("dispose", "dispose"),
				],
			)
		},

		"window.createTreeView" => {
			("window.treeView", &[("reveal", "reveal"), ("dispose", "dispose")])
		},

		"window.createQuickPick" => {
			(
				"window.quickPick",

				&[
					("setItems", "setItems"),

					("setActiveItems", "setActiveItems"),

					("show", "show"),

					("hide", "hide"),

					("accept", "accept"),

					("dispose", "dispose"),
				],
			)
		},

		"window.createInputBox" => {
			(
				"window.inputBox",

				&[
					("setValue", "setValue"),

					("show", "show"),

					("hide", "hide"),

					("accept", "accept"),

					("dispose", "dispose"),
				],
			)
		},

		"window.createStatusBarItem" => {
			(
				"window.statusBarItem",

				&[
					("setText", "setText"),

					("show", "show"),

					("hide", "hide"),

					("dispose", "dispose"),
				],
			)
		},

		"languages.createDiagnosticCollection" => {
			(
				"languages.diagnosticCollection",

				&[
					("set", "set"),

					("delete", "delete"),

					("clear", "clear"),

					("dispose", "dispose"),
				],
			)
		},

		"env.createTelemetryLogger" => {
			(
				"env.telemetryLogger",

				&[
					("logUsage", "logUsage"),

					("logError", "logError"),

					("dispose", "dispose"),

					("onDidChangeLogLevel", "onDidChangeLogLevel"),

					("entries", "entries"),
				],
			)
		},

		_ => return serde_json::json!({}),
	};

	let mut Map = serde_json::Map::new();

	for (Guest, Builtin) in Methods {
		let _ = Map.insert(
			(*Guest).to_string(),

			serde_json::json!(format!("{Prefix}.{Builtin}")),
		);
	}

	serde_json::Value::Object(Map)
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use anyhow::Result;

use base64::Engine;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	API::{
		Types::{
			Completion::CompletionItem::Struct as CompletionItem,
			Document::TextDocumentIdentifier::Struct as TextDocumentIdentifier,
			Geometry::Position::Struct as Position,
		},
		VSCode::{
			Contract::{
				Disposable::Struct as Disposable,
				DocumentSelector::Type as DocumentSelector,
			},
			ExtensionSurface::VSCodeAPI::Struct as VSCodeAPI,
			LanguageSurface::CompletionItemProvider::{
				CompletionContext::Struct as CompletionContext,
				CompletionItemProvider::Trait as CompletionItemProviderTrait,
			},
			WorkspaceSurface::Workspace::WorkspaceFolder::Struct as WorkspaceFolder,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};

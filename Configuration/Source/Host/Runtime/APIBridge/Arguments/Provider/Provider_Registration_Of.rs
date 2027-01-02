//! # Host::Runtime::APIBridge::Arguments::Provider::Provider_Registration_Of: map a Mountain ext-host provider request method to the Grove provider-registration built-in that owns its callback routing
//!
//! ## Contract
//!
//! - map a Mountain ext-host provider request method to the Grove
//!   provider-registration built-in that owns its callback routing.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Map a Mountain ext-host provider request method to the Grove
/// provider-registration built-in that owns its callback routing.
///
/// The callback name passed to the guest is the original `$...` method name,
/// so guest glue can dispatch it the same way it handles the ext-host
/// protocol. Unknown methods return `None`.
pub fn Fn(Method: &str) -> Option<&'static str> {
	Some(match Method {
		"$provideCompletionItems"
		| "$resolveCompletionItem"
		| "$releaseCompletionItems" => "languages.registerCompletionItemProvider",

		"$provideHover" | "$releaseHover" => "languages.registerHoverProvider",

		"$provideSignatureHelp" | "$releaseSignatureHelp" => {
			"languages.registerSignatureHelpProvider"
		},

		"$provideDefinition" => "languages.registerDefinitionProvider",

		"$provideTypeDefinition" => "languages.registerTypeDefinitionProvider",

		"$provideImplementation" => "languages.registerImplementationProvider",

		"$provideReferences" => "languages.registerReferenceProvider",

		"$provideDocumentHighlights" => {
			"languages.registerDocumentHighlightProvider"
		},

		"$provideDocumentSymbols" => "languages.registerDocumentSymbolProvider",

		"$provideWorkspaceSymbols"
		| "$resolveWorkspaceSymbol"
		| "$releaseWorkspaceSymbols" => "languages.registerWorkspaceSymbolProvider",

		"$provideCodeActions"
		| "$resolveCodeAction"
		| "$releaseCodeActions" => "languages.registerCodeActionsProvider",

		"$provideCodeLenses" | "$resolveCodeLens" | "$releaseCodeLenses" => {
			"languages.registerCodeLensProvider"
		},

		"$provideDocumentFormattingEdits" => {
			"languages.registerDocumentFormattingEditProvider"
		},

		"$provideDocumentRangeFormattingEdits"
		| "$provideDocumentRangesFormattingEdits" => {
			"languages.registerDocumentRangeFormattingEditProvider"
		},

		"$provideOnTypeFormattingEdits" => {
			"languages.registerOnTypeFormattingEditProvider"
		},

		"$provideRenameEdits" | "$resolveRenameLocation" => {
			"languages.registerRenameProvider"
		},

		"$provideDocumentLinks"
		| "$resolveDocumentLink"
		| "$releaseDocumentLinks" => "languages.registerDocumentLinkProvider",

		"$provideDocumentColors" | "$provideColorPresentations" => {
			"languages.registerColorProvider"
		},

		"$provideFoldingRanges" => "languages.registerFoldingRangeProvider",

		"$provideDeclaration" => "languages.registerDeclarationProvider",

		"$provideSelectionRanges" => "languages.registerSelectionRangeProvider",

		"$provideInlayHints" | "$resolveInlayHint" | "$releaseInlayHints" => {
			"languages.registerInlayHintsProvider"
		},

		"$provideDocumentSemanticTokens" | "$releaseDocumentSemanticTokens" => {
			"languages.registerDocumentSemanticTokensProvider"
		},

		"$provideDocumentRangeSemanticTokens" => {
			"languages.registerDocumentRangeSemanticTokensProvider"
		},

		"$provideLinkedEditingRanges" => {
			"languages.registerLinkedEditingRangeProvider"
		},

		"$provideEvaluatableExpression" => {
			"languages.registerEvaluatableExpressionProvider"
		},

		"$provideInlineValues" => "languages.registerInlineValuesProvider",

		"$providePasteEdits"
		| "$prepareDocumentPaste"
		| "$resolvePasteEdit"
		| "$releasePasteEdits" => "languages.registerDocumentPasteEditProvider",

		"$provideDocumentOnDropEdits"
		| "$resolveDropEdit"
		| "$releaseDocumentOnDropEdits" => {
			"languages.registerDocumentDropEditProvider"
		},

		"$provideInlineCompletions" => {
			"languages.registerInlineCompletionItemProvider"
		},

		"$provideMultiDocumentHighlights" => {
			"languages.registerMultiDocumentHighlightProvider"
		},

		"$provideNewSymbolNames" => "languages.registerNewSymbolNamesProvider",

		"$provideStructuralDiff" => "languages.registerStructuralDiffProvider",

		"$prepareCallHierarchy"
		| "$provideCallHierarchyIncomingCalls"
		| "$provideCallHierarchyOutgoingCalls"
		| "$releaseCallHierarchy" => "languages.registerCallHierarchyProvider",

		"$prepareTypeHierarchy"
		| "$provideTypeHierarchySubtypes"
		| "$provideTypeHierarchySupertypes"
		| "$releaseTypeHierarchy" => "languages.registerTypeHierarchyProvider",

		"$provideFileDecoration" => "window.registerFileDecorationProvider",

		"$provideTreeChildren" => "window.registerTreeDataProvider",

		"$provideTextDocumentContent" => {
			"workspace.registerTextDocumentContentProvider"
		},

		_ => return None,
	})
}

use std::sync::Arc;

use anyhow::Result;
use base64::Engine;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	API::{
		Types::{
			Completion::CompletionItem::CompletionCompletionItem as CompletionItem,
			Document::TextDocumentIdentifier::DocumentTextDocumentIdentifier as TextDocumentIdentifier,
			Geometry::Position::GeometryPosition as Position,
		},
		VSCode::{
			Contract::{
				Disposable::ContractDisposable as Disposable,
				DocumentSelector::ContractDocumentSelector as DocumentSelector,
			},
			ExtensionSurface::VSCodeAPI::ExtensionSurfaceVSCodeAPI as VSCodeAPI,
			LanguageSurface::CompletionItemProvider::{
				CompletionContext::CompletionItemProviderCompletionContext as CompletionContext,
				CompletionItemProvider::CompletionItemProviderCompletionItemProvider as CompletionItemProviderTrait,
			},
			WorkspaceSurface::Workspace::WorkspaceFolder::WorkspaceWorkspaceFolder as WorkspaceFolder,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};

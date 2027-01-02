//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Languages: Languages built-in dispatch arm leaves
//!
//! ## Contract
//!
//! - Declares the one-arm dispatch leaves in the `Languages` family; each child owns one
//!   original `DispatchBuiltin` method arm through its nameless `Fn`.
//! - `MUST NOT` define dispatch here; each leaf owns one arm.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod DiagnosticCollectionSet;
pub mod DiagnosticCollectionDelete;
pub mod DiagnosticCollectionClear;
pub mod GetLanguages;
pub mod Match;
pub mod CreateDiagnosticCollection;
pub mod SetLanguageConfiguration;
pub mod SetTextDocumentLanguage;
pub mod CreateLanguageStatusItem;
pub mod OnDidChangeDiagnostics;
pub mod RegisterCompletionItemProvider;
pub mod RegisterHoverProvider;
pub mod RegisterDefinitionProvider;
pub mod RegisterReferenceProvider;
pub mod RegisterCodeActionsProvider;
pub mod RegisterDocumentHighlightProvider;
pub mod RegisterDocumentSymbolProvider;
pub mod RegisterWorkspaceSymbolProvider;
pub mod RegisterRenameProvider;
pub mod RegisterDocumentFormattingEditProvider;
pub mod RegisterDocumentRangeFormattingEditProvider;
pub mod RegisterOnTypeFormattingEditProvider;
pub mod RegisterSignatureHelpProvider;
pub mod RegisterCodeLensProvider;
pub mod RegisterFoldingRangeProvider;
pub mod RegisterSelectionRangeProvider;
pub mod RegisterDocumentSemanticTokensProvider;
pub mod RegisterDocumentRangeSemanticTokensProvider;
pub mod RegisterInlayHintsProvider;
pub mod RegisterTypeHierarchyProvider;
pub mod RegisterCallHierarchyProvider;
pub mod RegisterLinkedEditingRangeProvider;
pub mod RegisterDeclarationProvider;
pub mod RegisterImplementationProvider;
pub mod RegisterTypeDefinitionProvider;
pub mod RegisterDocumentLinkProvider;
pub mod RegisterColorProvider;
pub mod RegisterDocumentDropEditProvider;
pub mod RegisterDocumentPasteEditProvider;
pub mod RegisterEvaluatableExpressionProvider;
pub mod RegisterInlineValuesProvider;
pub mod RegisterInlineCompletionItemProvider;
pub mod RegisterMultiDocumentHighlightProvider;
pub mod RegisterNewSymbolNamesProvider;
pub mod RegisterStructuralDiffProvider;

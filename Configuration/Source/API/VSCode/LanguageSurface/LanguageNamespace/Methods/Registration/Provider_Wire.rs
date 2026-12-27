//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Registration::Provider_Wire: Map a LanguageNamespace provider type to Mountain's registration wire
//!
//! ## Contract
//!
//! - `Fn(<ProviderType>) -> Option<&'static str>`: maps the camelCase provider
//!   type used by `register` / `register_with_trigger` to the snake-case
//!   `register_*_provider` wire Mountain's language-feature registry accepts
//!   (without the `register_` prefix).
//!
//! ## Limits
//!
//! - Unknown provider types return `None`, so callers keep the legacy
//!   `register_<ProviderType>` spelling for them.

/// Map a LanguageNamespace provider type to Mountain's snake-case registration
/// wire (without the `register_` prefix).
pub(in crate::API::VSCode::LanguageSurface::LanguageNamespace) fn Fn(
	ProviderType:&str,
) -> Option<&'static str> {
	Some(match ProviderType {
		"callHierarchy" => "call_hierarchy_provider",

		"codeAction" => "code_actions_provider",

		"codeLens" => "code_lens_provider",

		"color" => "color_provider",

		"completion" => "completion_item_provider",

		"declaration" => "declaration_provider",

		"definition" => "definition_provider",

		"documentDropEdit" => "document_drop_edit_provider",

		"documentFormatting" => "document_formatting_provider",

		"documentHighlight" => "document_highlight_provider",

		"documentLink" => "document_link_provider",

		"documentPasteEdit" => "document_paste_edit_provider",

		"documentRangeFormatting" => {
			"document_range_formatting_provider"
		},

		"documentRangeSemanticTokens" => {
			"document_range_semantic_tokens_provider"
		},

		"documentSymbol" => "document_symbol_provider",

		"evaluatableExpression" => "evaluatable_expression_provider",

		"foldingRange" => "folding_range_provider",

		"hover" => "hover_provider",

		"implementation" => "implementation_provider",

		"inlayHints" => "inlay_hints_provider",

		"inlineCompletionItem" => "inline_completion_item_provider",

		"inlineValues" => "inline_values_provider",

		"linkedEditingRange" => "linked_editing_range_provider",

		"multiDocumentHighlight" => "multi_document_highlight_provider",

		"newSymbolNames" => "new_symbol_names_provider",

		"onTypeFormatting" => "on_type_formatting_provider",

		"references" => "reference_provider",

		"rename" => "rename_provider",

		"selectionRange" => "selection_range_provider",

		"semanticTokens" => "semantic_tokens_provider",

		"signatureHelp" => "signature_help_provider",

		"structuralDiff" => "structural_diff_provider",

		"typeDefinition" => "type_definition_provider",

		"typeHierarchy" => "type_hierarchy_provider",

		"workspaceSymbol" => "work_space_symbol_provider",

		_ => return None,
	})
}

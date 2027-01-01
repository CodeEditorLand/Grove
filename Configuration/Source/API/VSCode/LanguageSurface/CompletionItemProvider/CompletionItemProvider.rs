//! # VSCode::LanguageSurface::CompletionItemProvider::CompletionItemProvider: completion item provider
//!
//! ## Contract
//!
//! - `Trait::ProvideCompletionItems(<Document>, <Position>, <Context>, <Token>)
//!   -> Vec<CompletionItem>`: returns the completion items for the document
//!   position and context.
//! - `MUST` be `Send + Sync`, so a provider can be shared across threads.
//!
//! ## Limits
//!
//! - Defines no cancellation semantics for the token; the token is an opaque
//!   `Option<String>`.
//! - Has no error channel; failures are not representable in the return type.

/// Completion item provider
pub trait CompletionItemProviderCompletionItemProvider: Send + Sync {
	/// Provide completion items at the given position
	///
	/// # Arguments
	///
	/// * `document` - The text document identifier
	/// * `position` - The position in the document
	/// * `context` - The completion context
	/// * `token` - Optional cancellation token
	///
	/// # Returns
	///
	/// A vector of completion items
	fn ProvideCompletionItems(
		&self,

		document: TextDocumentIdentifier,

		position: Position,

		context: CompletionContext,

		token: Option<String>,
	) -> Vec<CompletionItem>;
}

use crate::API::{
	Types::{
		Completion::CompletionItem::CompletionCompletionItem as CompletionItem,
		Document::TextDocumentIdentifier::DocumentTextDocumentIdentifier as TextDocumentIdentifier,
		Geometry::Position::GeometryPosition as Position,
	},
	VSCode::LanguageSurface::CompletionItemProvider::CompletionContext::CompletionItemProviderCompletionContext as CompletionContext,
};

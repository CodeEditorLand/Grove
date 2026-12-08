//! # crate::API::VSCode::CompletionItemProvider::CompletionItemProvider: Completion item provider
//!
//! ## What this is
//!
//! Completion item provider
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it
//!   cannot drift from a copy elsewhere in the module.

use crate::API::Types::CompletionItem::CompletionItem;
use crate::API::Types::Position::Position;
use crate::API::Types::TextDocumentIdentifier::TextDocumentIdentifier;
use crate::API::VSCode::CompletionItemProvider::CompletionContext::CompletionContext;

/// Completion item provider
pub trait CompletionItemProvider: Send + Sync {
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
	fn provide_completion_items(
		&self,

		document:TextDocumentIdentifier,

		position:Position,

		context:CompletionContext,

		token:Option<String>,
	) -> Vec<CompletionItem>;
}

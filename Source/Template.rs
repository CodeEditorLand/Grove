//! # Template: the Element index card for Grove
//!
//! ## Contract
//!
//! - `Emoji: &str`: the emoji the index card leads with.
//! - `Template(Model: &Model) -> impl View + use<'_>`: renders the emoji, then
//!   a Markdown link to `Model.URL` labelled with `Model.Name`.
//! - `MUST` take the name and link from
//!   `TemplateCore::Model::TemplateCoreModelRow`; neither is typed into the
//!   template.
//!
//! ## Limits
//!
//! - Does not escape Markdown metacharacters in the model values; the literal
//!   pieces are HTML-inert and Topcoat escapes the interpolated text.
//! - Renders only the card line; `Maintain Template` collects this file, feeds
//!   it the model and writes `Land/Element/README.md`.

/// The emoji this Element's index card leads with.
pub const Emoji: &str = "🌳";

/// Render this Element's index card.
pub fn Template(Model: &Model) -> impl View + use<'_> {
	let cx = Cx::new();

	view! {
		(Emoji) " [**" (Model.Name.clone()) "**](" (Model.URL.clone()) ")"
	}
}

use topcoat::{
	context::Cx,
	view::{View, view},
};
use ::TemplateCore::Model::TemplateCoreModelRow as Model;

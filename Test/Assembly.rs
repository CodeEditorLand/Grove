//! # LibraryGrove::Test::Assembly: Element assembly declaration test
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly_Test!(Grove, "Grove")`: generates the
//!   test that folds `LibraryGrove::Assembly` and checks the declaration passes
//!   `Check` with every material carrying an address.
//! - `MUST` fail when the graph does not fold or a material has no address
//!   (mechanism: the macro-generated test assertion).
//!
//! ## Limits
//!
//! - Covers only the assembly declaration; it does not exercise transport, WASM
//!   or host behaviour.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use LibraryGrove as Grove;

Compositional::Element_Assembly_Test!(Grove, "Grove");

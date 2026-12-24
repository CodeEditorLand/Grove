//! # VSCode::WindowSurface::Window::Methods::Events::Editor: Editor methods
//!
//! ## Contract
//!
//! - Declares the children `OnDidChangeActiveTextEditor`,
//!   `OnDidChangeTextEditorOptions`, `OnDidChangeTextEditorSelection`,
//!   `OnDidChangeTextEditorViewColumn`, `OnDidChangeTextEditorVisibleRanges`,
//!   `OnDidChangeVisibleTextEditors`; each leaf holds one single-method `impl
//!   Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod OnDidChangeActiveTextEditor;

pub mod OnDidChangeTextEditorOptions;

pub mod OnDidChangeTextEditorSelection;

pub mod OnDidChangeTextEditorViewColumn;

pub mod OnDidChangeTextEditorVisibleRanges;

pub mod OnDidChangeVisibleTextEditors;

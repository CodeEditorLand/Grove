//! # VSCode::WindowSurface::Window::Methods::Events::Notebook: Notebook methods
//!
//! ## Contract
//!
//! - Declares the children `OnDidChangeActiveNotebookEditor`,
//!   `OnDidChangeNotebookEditorSelection`,
//!   `OnDidChangeNotebookEditorVisibleRanges`,
//!   `OnDidChangeVisibleNotebookEditors`; each leaf holds one single-method
//!   `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod OnDidChangeActiveNotebookEditor;

pub mod OnDidChangeNotebookEditorSelection;

pub mod OnDidChangeNotebookEditorVisibleRanges;

pub mod OnDidChangeVisibleNotebookEditors;

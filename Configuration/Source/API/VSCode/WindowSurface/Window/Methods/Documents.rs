//! # VSCode::WindowSurface::Window::Methods::Documents: Documents methods
//!
//! ## Contract
//!
//! - Declares the children `ShowNotebookDocument`, `ShowTextDocument`,
//!   `ShowTextDocumentWithOptions`; each leaf holds one single-method `impl
//!   Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod ShowNotebookDocument;

pub mod ShowTextDocument;

pub mod ShowTextDocumentWithOptions;

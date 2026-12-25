//! # VSCode::WindowSurface::Window::Methods::State::Cache: Cache methods
//!
//! ## Contract
//!
//! - Declares the children `ActiveTextEditor`, `ActiveTextEditorAsync`,
//!   `PrimeActiveTextEditor`, `PrimeVisibleTextEditors`, `VisibleTextEditors`,
//!   `VisibleTextEditorsAsync`; each leaf holds one single-method `impl
//!   Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod ActiveTextEditor;

pub mod ActiveTextEditorAsync;

pub mod PrimeActiveTextEditor;

pub mod PrimeVisibleTextEditors;

pub mod VisibleTextEditors;

pub mod VisibleTextEditorsAsync;

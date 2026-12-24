//! # VSCode::WindowSurface::Window::Methods::Events: Events methods
//!
//! ## Contract
//!
//! - Declares the children `Editor`, `General`, `Notebook`, `Subscribe`,
//!   `Terminal`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Editor;

pub mod General;

pub mod Notebook;

pub mod Subscribe;

pub mod Terminal;

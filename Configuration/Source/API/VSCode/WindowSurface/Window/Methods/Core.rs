//! # VSCode::WindowSurface::Window::Methods::Core: Core methods
//!
//! ## Contract
//!
//! - Declares the children `Construction`, `Transport`; each leaf holds one
//!   single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Construction;

pub mod Transport;

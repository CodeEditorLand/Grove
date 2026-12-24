//! # VSCode::WindowSurface::Window::Methods::Events::General: General methods
//!
//! ## Contract
//!
//! - Declares the children `OnDidChangeActiveColorTheme`,
//!   `OnDidChangeWindowState`; each leaf holds one single-method `impl
//!   Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod OnDidChangeActiveColorTheme;

pub mod OnDidChangeWindowState;

//! # VSCode::WindowSurface::Window::Methods::State::WindowState: WindowState methods
//!
//! ## Contract
//!
//! - Declares the children `ActiveColorTheme`, `ActiveColorThemeAsync`,
//!   `PrimeActiveColorTheme`, `PrimeWindowState`, `State`, `StateAsync`; each
//!   leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod ActiveColorTheme;

pub mod ActiveColorThemeAsync;

pub mod PrimeActiveColorTheme;

pub mod PrimeWindowState;

pub mod State;

pub mod StateAsync;

//! # VSCode::WindowSurface::Window::Methods::Registration: Registration methods
//!
//! ## Contract
//!
//! - Declares the children `RegisterCustomEditorProvider`,
//!   `RegisterCustomEditorProviderWithOptions`,
//!   `RegisterFileDecorationProvider`, `RegisterTreeDataProvider`,
//!   `RegisterURIHandler`, `RegisterWebviewPanelSerializer`,
//!   `RegisterWebviewViewProvider`; each leaf holds one single-method `impl
//!   Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod RegisterCustomEditorProvider;

pub mod RegisterCustomEditorProviderWithOptions;

pub mod RegisterFileDecorationProvider;

pub mod RegisterTreeDataProvider;

pub mod RegisterURIHandler;

pub mod RegisterWebviewPanelSerializer;

pub mod RegisterWebviewViewProvider;

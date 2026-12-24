//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Refactoring: Refactoring methods
//!
//! ## Contract
//!
//! - Declares the children `RegisterCodeActionsProvider`,
//!   `RegisterRenameProvider`; each leaf holds one single-method `impl
//!   Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod RegisterCodeActionsProvider;

pub mod RegisterRenameProvider;

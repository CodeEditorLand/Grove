//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers: Providers methods
//!
//! ## Contract
//!
//! - Declares the children `Editing`, `Intelligence`, `Navigation`,
//!   `Refactoring`, `Semantic`, `Symbols`; each leaf holds one single-method
//!   `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Editing;

pub mod Intelligence;

pub mod Navigation;

pub mod Refactoring;

pub mod Semantic;

pub mod Symbols;

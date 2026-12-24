//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Diagnostics: Diagnostics methods
//!
//! ## Contract
//!
//! - Declares the children `CreateDiagnosticCollection`,
//!   `OnDidChangeDiagnostics`; each leaf holds one single-method `impl
//!   Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod CreateDiagnosticCollection;

pub mod OnDidChangeDiagnostics;

//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Providers::Navigation: Navigation methods
//!
//! ## Contract
//!
//! - Declares the children `RegisterCallHierarchyProvider`,
//!   `RegisterDeclarationProvider`, `RegisterDefinitionProvider`,
//!   `RegisterImplementationProvider`, `RegisterLinkedEditingRangeProvider`,
//!   `RegisterReferenceProvider`, `RegisterTypeDefinitionProvider`,
//!   `RegisterTypeHierarchyProvider`; each leaf holds one single-method `impl
//!   Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod RegisterCallHierarchyProvider;

pub mod RegisterDeclarationProvider;

pub mod RegisterDefinitionProvider;

pub mod RegisterImplementationProvider;

pub mod RegisterLinkedEditingRangeProvider;

pub mod RegisterReferenceProvider;

pub mod RegisterTypeDefinitionProvider;

pub mod RegisterTypeHierarchyProvider;

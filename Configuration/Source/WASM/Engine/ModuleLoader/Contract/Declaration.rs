//! # WASM::Engine::ModuleLoader::Contract::Declaration: import declarations
//!
//! ## Contract
//!
//! - Declares `ImportDeclaration` and `ImportKind`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod ImportDeclaration;

pub mod ImportKind;

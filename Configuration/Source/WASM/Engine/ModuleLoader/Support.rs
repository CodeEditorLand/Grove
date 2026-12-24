//! # WASM::Engine::ModuleLoader::Support: shared loader helpers
//!
//! ## Contract
//!
//! - Declares `CompileBytesWithOptions`, `ComputeHashValue`,
//!   `GenerateInstanceID`, `GenerateModuleID` and `OptionsKey`.
//! - `MUST NOT` define a function in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

pub mod CompileBytesWithOptions;

pub mod ComputeHashValue;

pub mod GenerateInstanceID;

pub mod GenerateModuleID;

pub mod OptionsKey;

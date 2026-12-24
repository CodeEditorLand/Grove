//! # WASM::Engine::ModuleLoader::Methods::Instantiation: module instantiation
//!
//! ## Contract
//!
//! - Declares `CreateStoreFor`, `InstantiateCompiled`,
//!   `InstantiateCompiledWithExports`, `InstantiateWithExports`,
//!   `InstantiateWithLinker` and `instantiate`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod CreateStoreFor;

pub mod InstantiateCompiled;

pub mod InstantiateCompiledWithExports;

pub mod InstantiateWithExports;

pub mod InstantiateWithLinker;

pub mod Instantiate;

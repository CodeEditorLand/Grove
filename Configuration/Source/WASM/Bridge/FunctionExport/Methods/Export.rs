//! # WASM::Bridge::FunctionExport::Methods::Export: linker export
//!
//! ## Contract
//!
//! - Declares `ExportSingleFunction` and `ExportToLinker`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod ExportSingleFunction;

pub mod ExportToLinker;

//! # WASM::Bridge::FunctionExport::Methods::Conversion: ABI conversion helpers
//!
//! ## Contract
//!
//! - Declares `ConvertArgsFromGuest`, `ConvertReturnForGuest`, `ErrorSentinel`,
//!   `RecordStats` and `WasmtimeTypesFromSignature`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod ConvertArgsFromGuest;

pub mod ConvertReturnForGuest;

pub mod ErrorSentinel;

pub mod RecordStats;

pub mod WasmtimeTypesFromSignature;

//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch: bridge call dispatch
//!
//! ## Contract
//!
//! - Declares `Call`, `DispatchBuiltin` and `ExecuteMethod`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Call;

pub mod DispatchBuiltin;

pub mod ExecuteMethod;

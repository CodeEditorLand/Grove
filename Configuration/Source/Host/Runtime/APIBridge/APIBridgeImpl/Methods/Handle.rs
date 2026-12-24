//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Handle: handle lifecycle
//!
//! ## Contract
//!
//! - Declares `DisposeHandle`, `Find_Handle`, `Handle_Info`, `Handle_Result`,
//!   `Resolve_Handle_Id` and `RetainHandle`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod DisposeHandle;

pub mod Find_Handle;

pub mod Handle_Info;

pub mod Handle_Result;

pub mod Resolve_Handle_Id;

pub mod RetainHandle;

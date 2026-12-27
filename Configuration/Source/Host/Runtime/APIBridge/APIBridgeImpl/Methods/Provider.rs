//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Provider: provider callbacks
//!
//! ## Contract
//!
//! - Declares `DispatchMountainProviderRequest`, `EmitEvent`,
//!   `InvokeProviderCallback` and `Provider_Owner`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod DispatchMountainProviderRequest;

pub mod EmitEvent;

pub mod InvokeProviderCallback;

pub mod Provider_Owner;

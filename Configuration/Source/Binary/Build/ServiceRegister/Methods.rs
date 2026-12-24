//! # Binary::Build::ServiceRegister::Methods: registration methods
//!
//! ## Contract
//!
//! - Declares `ListServices`, `QueryService`, `RegisterWithMountain`,
//!   `SendHeartbeat`, `StartHeartbeatLoop`, `UnregisterFromMountain` and
//!   `UpdateRegistration`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod ListServices;

pub mod QueryService;

pub mod RegisterWithMountain;

pub mod SendHeartbeat;

pub mod StartHeartbeatLoop;

pub mod UnregisterFromMountain;

pub mod UpdateRegistration;

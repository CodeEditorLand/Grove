//! # Binary::Build::ServiceRegister::Contract: registration records and types
//!
//! ## Contract
//!
//! - Declares `HeartbeatHandle`, `ServiceRegistration`,
//!   `ServiceRegistrationResult` and `ServiceType`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod HeartbeatHandle;

pub mod ServiceRegistration;

pub mod ServiceRegistrationResult;

pub mod ServiceType;

//! # Host::Configuration::Concurrency: how many guests may activate at once
//!
//! ## Contract
//!
//! - `MaxConcurrentActivations: usize = 100`: upper bound on guest activations
//!   running at the same time.
//! - `MUST` keep this bound equal to the value enforced by
//!   `HostConfig::ActivationConcurrency` and advertised by the transport
//!   capability.
//!
//! ## Limits
//!
//! - The constant states the ceiling only; `HostConfig::ActivationConcurrency`
//!   clamps to it and `ActivationEngine`'s semaphore enforces it.
//!
//! Because: a guest's synchronous `activate` call occupies one blocking thread
//! until the guest returns or traps.

/// Upper bound on guest activations that may run at the same time
pub const MaxConcurrentActivations: usize = 100;

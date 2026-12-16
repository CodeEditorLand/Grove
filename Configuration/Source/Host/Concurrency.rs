//! # Host::Concurrency: how many guests may activate at once
//!
//! ## What this is
//!
//! Upper bound on guest activations that may run at the same time. A guest's
//! `activate` export is synchronous Wasmtime work: the call runs until the
//! guest returns or its fuel/epoch budget traps it. Each running guest
//! therefore owns one blocking thread, and this constant is the ceiling on how
//! many of those may exist at once.
//!
//! ## What it refuses
//!
//! - An advertised pool the host does not have:
//!   `Config::HostConfig::ActivationConcurrency` clamps the configured capacity
//!   to this constant, and the transport capability reports this same constant,
//!   so the advertised concurrency cannot drift from the mechanism that
//!   enforces it.

/// Upper bound on guest activations that may run at the same time
pub const MAX_CONCURRENT_ACTIVATIONS:usize = 100;

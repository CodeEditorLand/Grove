//! # Common::Traits: shared Grove traits
//!
//! ## Contract
//!
//! - Declares the category children: `Error` (`GroveError`, `GroveResult`),
//!   `Extension` (`ExtensionContext`, `ExtensionMetadata`), `Identity`
//!   (`Identifiable`, `Named`, `Versioned`), `Lifecycle` (`Configurable`,
//!   `Resettable`, `Disposable`, `ContextClone`, `Stateful`, `Observable`,
//!   `Validatable`) and `Operation` (`Serializable`, `Retryable`,
//!   `RetryableTrait`), plus the test module.
//! - Traits define the shared accessor and lifecycle contracts.
//! - `GroveError` / `GroveResult<<T>>`: this module's `thiserror` error enum
//!   and result alias.
//! - `Serializable`: blanket-implemented for every `Serialize + Deserialize`
//!   type; `ToJSON`, `ToJSONPretty` and `FromJSON` return `anyhow::Result`.
//! - `Retryable::ExecuteWithRetry(<Operation>, <MaxRetries>, <DelayMs>) ->
//!   anyhow::Result<T>`: retries until success or exhaustion, sleeping
//!   `delay_ms` between attempts.
//! - `Configurable::configure`, `Resettable::reset`, `Disposable::dispose`,
//!   `ContextClone::CloneWithContext`, `Stateful::SetState`/`RestoreState`,
//!   `Observable::subscribe`/`unsubscribe` and `Validatable::validate`: return
//!   `anyhow::Result<()>`.
//!
//! ## Limits
//!
//! - Traits other than `Serializable` provide no implementation; implementors
//!   own their behaviour and errors.
//! - `ExecuteWithRetry` uses blocking `std::thread::sleep` and attempts
//!   `max_retries + 1` times.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.

pub mod Error;

pub mod Extension;

pub mod Identity;

pub mod Lifecycle;

pub mod Operation;

#[cfg(test)]
mod Test;

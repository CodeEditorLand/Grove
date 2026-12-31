//! # Common::Result: the common result alias
//!
//! ## Contract
//!
//! - `Type<T> = anyhow::Result<T>`: the common result type for Grove
//!   operations.
//!
//! ## Limits
//!
//! - An alias only; it adds no error variants.

/// Common result type for Grove operations.
pub type CommonResultType<T> = anyhow::Result<T>;

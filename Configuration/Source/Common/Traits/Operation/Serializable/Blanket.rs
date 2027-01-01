//! # Common::Traits::Operation::Serializable::Blanket: blanket serialization impl
//!
//! ## Contract
//!
//! - Implements `Serializable::OperationSerializable` for every `Serialize +
//!   Deserialize` type.
//!
//! ## Limits
//!
//! - Blanket impl only; no behaviour of its own.

/// Blanket implementation of `Serializable` for all `Serialize + Deserialize`
/// types.
impl<T> OperationSerializable for T where
	T: Serialize + for<'de> Deserialize<'de>
{
}

use serde::{Deserialize, Serialize};

use super::OperationSerializable;

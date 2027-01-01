//! # Common::Traits::Operation::Serializable: JSON serialization contract
//!
//! ## Contract
//!
//! - `OperationSerializable`: `ToJSON`, `ToJSONPretty` and `FromJSON` returning
//!   `anyhow::Result`.
//! - `Blanket::Trait`: blanket-implemented for every `Serialize + Deserialize`
//!   type.
//!
//! ## Limits
//!
//! - Delegates to `serde_json`; no custom codec.

pub mod Blanket;

/// Trait for objects that can be serialized to/from JSON.
pub trait OperationSerializable: Serialize + for<'de> Deserialize<'de> {

	/// Serializes to a JSON string.
	fn ToJSON(&self) -> anyhow::Result<String> {
		G!(serde_json::to_string(self) |> Try_Anyhow("Serialization failed: {}"))
	}

	/// Serializes to a pretty-printed JSON string.
	fn ToJSONPretty(&self) -> anyhow::Result<String> {
		G!(serde_json::to_string_pretty(self) |> Try_Anyhow("Serialization failed: {}"))
	}

	/// Deserializes from a JSON string.
	fn FromJSON(json:&str) -> anyhow::Result<Self>
	where
		Self: Sized, {
		G!(serde_json::from_str(json) |> Try_Anyhow("Deserialization failed: {}"))
	}
}

use serde::{Deserialize, Serialize};

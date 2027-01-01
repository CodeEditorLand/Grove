//! # VSCode::WorkspaceSurface::WorkspaceFS::Support::ParseBytes: parse a byte payload
//!
//! ## Contract
//!
//! - `Fn(<Value>, <Method>) -> Result<Vec<u8>, String>`: accepts a byte array,
//!   a base64 string or an object with
//!   `base64`/`contentBase64`/`buffer`/`bytes`/`data`/`content`.
//!
//! ## Limits
//!
//! - Refuses anything else with an error naming the method.

/// Parse a byte payload returned by the host.
pub(in crate::API::VSCode::WorkspaceSurface::WorkspaceFS) fn Fn(
	Value:&serde_json::Value,

	method:&str,
) -> Result<Vec<u8>, String> {

	match Value {
		serde_json::Value::Array(Items) => {
			Items
				.iter()
				.map(|Item| {
					Item.as_u64()
						.and_then(|Byte| u8::try_from(Byte).ok())
						.ok_or_else(|| {
							format!(
								"{}: byte array contains a non-byte value",

								method
							)
						})
				})
				.collect()
		},

		serde_json::Value::String(Text) => {
			G!((base64::engine::general_purpose::STANDARD
				.decode(Text)) |> Spanned("{}: invalid base64: {}", method))
		},

		serde_json::Value::Object(Object) => {
			if let Some(serde_json::Value::String(Text)) = Object.get("base64")

			{
				G!((base64::engine::general_purpose::STANDARD
					.decode(Text)) |> Spanned("{}: invalid base64: {}", method))
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("contentBase64")

			{
				G!((base64::engine::general_purpose::STANDARD
					.decode(Text)) |> Spanned("{}: invalid base64: {}", method))
			} else if let Some(Inner) = Object.get("buffer") {
				Fn(Inner, method)
			} else if let Some(Inner) = Object.get("bytes") {
				Fn(Inner, method)
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("data")

			{
				G!((base64::engine::general_purpose::STANDARD
					.decode(Text)) |> Spanned("{}: invalid base64: {}", method))
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("content")

			{
				G!((base64::engine::general_purpose::STANDARD
					.decode(Text)) |> Spanned("{}: invalid base64: {}", method))
			} else {
				Err(format!(
					"{}: object reply has no base64/contentBase64/buffer/bytes/data/content field",

					method
				))
			}
		},

		_ => {
			Err(format!(
				"{}: reply is not a byte array, base64 string or object",

				method
			))
		},
	}
}

use base64::Engine;

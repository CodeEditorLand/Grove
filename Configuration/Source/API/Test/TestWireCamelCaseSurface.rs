//! # API::Test::TestWireCamelCaseSurface: the rest of the renamed wire DTOs stay camelCase
//!
//! ## Contract
//!
//! - Asserts `TextDocumentItem` emits `languageId`, `CreateFileOptions` emits
//!   `ignoreIfExists`, `PartialResultParams` emits `partialResultToken` and
//!   `WorkDoneProgressParams` emits `workDoneToken`.
//! - Asserts no serialized object key in those payloads contains `_`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Pins the renamed fields the older camelCase test does not cover; it does
//!   not enumerate every DTO at compile time.

use crate::API::Types::{
	Document::{
		PartialResultParams::DocumentPartialResultParams as PartialResultParams,
		TextDocumentItem::DocumentTextDocumentItem as TextDocumentItem,
		WorkDoneProgressParams::DocumentWorkDoneProgressParams as WorkDoneProgressParams,
	},
	File::CreateFileOptions::FileCreateFileOptions as CreateFileOptions,
};

/// Recursively asserts that no object key in `Value` uses snake_case.
fn assert_no_snake_case_keys(Value: &serde_json::Value, Path: &str) {
	match Value {
		serde_json::Value::Object(Object) => {
			for (Key, Child) in Object {
				assert!(
					!Key.contains('_'),
					"wire key `{Key}` at `{Path}` is snake_case"
				);

				assert_no_snake_case_keys(Child, Key);
			}
		},

		serde_json::Value::Array(Items) => {
			for Item in Items {
				assert_no_snake_case_keys(Item, Path);
			}
		},

		_ => {},
	}
}

/// A text document item emits `languageId` and no snake_case key.
#[test]
fn text_document_item_emits_camel_case_language_id() {
	let Item = TextDocumentItem {
		language_id: "rust".to_string(),

		text: "fn main() {}".to_string(),

		uri: "file:///a.rs".to_string(),

		version: 1,
	};

	let JSON = serde_json::to_value(&Item).unwrap();

	assert_eq!(JSON["languageId"], "rust");

	assert!(JSON.get("language_id").is_none());

	assert_no_snake_case_keys(&JSON, "TextDocumentItem");
}

/// Create-file options emit `ignoreIfExists` and no snake_case key.
#[test]
fn create_file_options_emits_camel_case_ignore_if_exists() {
	let Options = CreateFileOptions {
		ignore_if_exists: Some(true),

		overwrite: Some(false),
	};

	let JSON = serde_json::to_value(&Options).unwrap();

	assert_eq!(JSON["ignoreIfExists"], true);

	assert_eq!(JSON["overwrite"], false);

	assert!(JSON.get("ignore_if_exists").is_none());

	assert_no_snake_case_keys(&JSON, "CreateFileOptions");
}

/// Partial-result params emit `partialResultToken`.
#[test]
fn partial_result_params_emit_camel_case_token() {
	let Params = PartialResultParams {
		partial_result_token: Some("token-1".to_string()),
	};

	let JSON = serde_json::to_value(&Params).unwrap();

	assert_eq!(JSON["partialResultToken"], "token-1");

	assert!(JSON.get("partial_result_token").is_none());

	assert_no_snake_case_keys(&JSON, "PartialResultParams");
}

/// Work-done progress params emit `workDoneToken`.
#[test]
fn work_done_progress_params_emit_camel_case_token() {
	let Params =
		WorkDoneProgressParams { work_done_token: Some("token-2".to_string()) };

	let JSON = serde_json::to_value(&Params).unwrap();

	assert_eq!(JSON["workDoneToken"], "token-2");

	assert!(JSON.get("work_done_token").is_none());

	assert_no_snake_case_keys(&JSON, "WorkDoneProgressParams");
}

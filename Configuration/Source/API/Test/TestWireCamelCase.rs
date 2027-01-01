//! # API::Test::TestWireCamelCase: the JSON-facing API types use camelCase wire names
//!
//! ## Contract
//!
//! - Asserts `CompletionItem` emits `sortText`/`filterText`, `Diagnostic` emits
//!   `relatedInformation`, `TextEdit` emits `newText` and `Extension` emits
//!   `isActive`, while each still deserializes the old snake_case spelling.

use crate::API::{
	Types::{
		Completion::CompletionItem::CompletionCompletionItem as CompletionItem,
		Diagnostic::Diagnostic::DiagnosticDiagnostic as Diagnostic,
		Geometry::{
			Position::GeometryPosition as Position,
			Range::GeometryRange as Range,
			TextEdit::GeometryTextEdit as TextEdit,
		},
	},
	VSCode::ExtensionSurface::Extension::ExtensionSurfaceExtension as Extension,
};

/// A completion item emits `sortText`/`filterText` and accepts the old keys.
#[test]
fn completion_item_emits_camel_case_text_fields() {
	let Item = CompletionItem {
		label: "l".to_string(),

		kind: None,

		detail: None,

		documentation: None,

		preselect: Some(true),

		sort_text: Some("s".to_string()),

		filter_text: Some("f".to_string()),
	};

	let JSON = serde_json::to_value(&Item).unwrap();

	assert_eq!(JSON["sortText"], "s");

	assert_eq!(JSON["filterText"], "f");

	assert_eq!(JSON["preselect"], true);

	assert!(JSON.get("sort_text").is_none());

	assert!(JSON.get("filter_text").is_none());

	let Legacy: CompletionItem = serde_json::from_value(serde_json::json!({
		"filter_text": "f",
		"label": "l",
		"sort_text": "s"
	}))
	.unwrap();

	assert_eq!(Legacy.sort_text.as_deref(), Some("s"));

	assert_eq!(Legacy.filter_text.as_deref(), Some("f"));
}

/// A diagnostic emits `relatedInformation` and accepts the old key.
#[test]
fn diagnostic_emits_camel_case_related_information() {
	let Message = Diagnostic {
		range: Range {
			start: Position { line: 0, character: 0 },

			end: Position { line: 0, character: 1 },
		},

		severity: None,

		code: None,

		source: None,

		message: "m".to_string(),

		tags: None,

		related_information: Some(Vec::new()),
	};

	let JSON = serde_json::to_value(&Message).unwrap();

	assert_eq!(JSON["relatedInformation"], serde_json::json!([]));

	assert!(JSON.get("related_information").is_none());

	let Legacy: Diagnostic = serde_json::from_value(serde_json::json!({
		"message": "m",
		"range": {
			"end": { "character": 1, "line": 0 },
			"start": { "character": 0, "line": 0 }
		},
		"related_information": []
	}))
	.unwrap();

	assert!(Legacy.related_information.is_some());
}

/// A text edit emits `newText` and accepts the old key.
#[test]
fn text_edit_emits_camel_case_new_text() {
	let Edit = TextEdit {
		range: Range {
			start: Position { line: 0, character: 0 },

			end: Position { line: 0, character: 1 },
		},

		new_text: "x".to_string(),
	};

	let JSON = serde_json::to_value(&Edit).unwrap();

	assert_eq!(JSON["newText"], "x");

	assert!(JSON.get("new_text").is_none());

	let Legacy: TextEdit = serde_json::from_value(serde_json::json!({
		"new_text": "x",
		"range": {
			"end": { "character": 1, "line": 0 },
			"start": { "character": 0, "line": 0 }
		}
	}))
	.unwrap();

	assert_eq!(Legacy.new_text, "x");
}

/// An extension emits `isActive` and accepts the old key.
#[test]
fn extension_emits_camel_case_is_active() {
	let Record = Extension {
		id: "publisher.name".to_string(),

		extension_path: "/ext".to_string(),

		is_active: true,

		package_json: serde_json::json!({ "name": "x" }),
	};

	let JSON = serde_json::to_value(&Record).unwrap();

	assert_eq!(JSON["isActive"], true);

	assert_eq!(JSON["extensionPath"], "/ext");

	assert_eq!(JSON["packageJSON"], serde_json::json!({ "name": "x" }));

	assert!(JSON.get("is_active").is_none());

	let Legacy: Extension = serde_json::from_value(serde_json::json!({
		"extensionPath": "/ext",
		"id": "publisher.name",
		"is_active": true,
		"packageJSON": {}
	}))
	.unwrap();

	assert!(Legacy.is_active);

	let Current: Extension = serde_json::from_value(serde_json::json!({
		"extensionPath": "/ext",
		"id": "publisher.name",
		"isActive": true,
		"packageJSON": {}
	}))
	.unwrap();

	assert!(Current.is_active);
}

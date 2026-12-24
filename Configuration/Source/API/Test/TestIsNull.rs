//! # API::Test::TestIsNull: `IsNull` recognises JSON null only

use super::super::*;

/// `IsNull` recognises JSON null only.
#[test]
fn Fn() {
	assert!(Utils::IsNull::Fn(&serde_json::Value::Null));

	assert!(!Utils::IsNull::Fn(&serde_json::json!(42)));
}

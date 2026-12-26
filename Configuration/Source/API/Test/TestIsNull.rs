//! # API::Test::TestIsNull: `IsNull` recognises JSON null only

/// `IsNull` recognises JSON null only.
#[test]
fn Fn() {

	assert!(Utils::IsNull::Fn(&serde_json::Value::Null));

	assert!(!Utils::IsNull::Fn(&serde_json::json!(42)));
}

use super::super::*;

//! # API::Test::TestJsonUtils: the JSON conversion helpers round-trip a typed value

use super::super::*;

/// `ToJSONValue` and `FromJSONValue` round-trip a typed value.
#[test]
fn Fn() {
	use serde::{Deserialize, Serialize};

	#[derive(Debug, Serialize, Deserialize, PartialEq)]
	struct TestValue {
		value:i32,
	}

	let value = TestValue { value:42 };

	let json = Utils::ToJSONValue::Fn(&value).unwrap();

	assert_eq!(json["value"], 42);

	let recovered:TestValue = Utils::FromJSONValue::Fn(&json).unwrap();

	assert_eq!(recovered, value);
}

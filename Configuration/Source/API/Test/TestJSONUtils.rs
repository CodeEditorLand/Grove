//! # API::Test::TestJSONUtils: the JSON conversion helpers round-trip a typed value

/// `ToJSONValue` and `FromJSONValue` round-trip a typed value.
#[test]
fn Fn() {
	#[derive(Debug, Serialize, Deserialize, PartialEq)]
	struct TestValue {
		value: i32,
	}

	let value = TestValue { value: 42 };

	let json = Utils::ToJSONValue::Fn(&value).unwrap();

	assert_eq!(json["value"], 42);

	let recovered: TestValue = Utils::FromJSONValue::Fn(&json).unwrap();

	assert_eq!(recovered, value);

	use serde::{Deserialize, Serialize};
}

use super::super::*;

//! # Host::Test::TestActivationResult: the shape of the activation result

use crate::Host::Runtime::Activation::Contract::Result::ActivationResult;

/// The activation result carries its identity, contributes and success flag.
#[test]
fn Fn() {
	let result = ActivationResult {
		contributes:vec!["command.test".to_string()],

		error:None,

		extension_id:"test.ext".to_string(),

		success:true,

		time_ms:100,
	};

	assert_eq!(result.extension_id, "test.ext");

	assert!(result.success);

	assert_eq!(result.contributes.len(), 1);
}

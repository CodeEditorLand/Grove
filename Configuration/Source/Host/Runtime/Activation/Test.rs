//! # Host::Runtime::Activation::Test: the activation tests
//!
//! ## Contract
//!
//! - Covers `ActivationEvent::FromStr`/`ToString`, `ActivationContext::default`
//!   and `WildMatch::matches`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here covers the engine, reports or errors.

#[cfg(test)]
mod Test {
	#[test]
	fn test_activation_event_parsing() {
		assert_eq!(
			ActivationEvent::EventActivationEvent::FromStr("*").unwrap(),
			ActivationEvent::EventActivationEvent::Star
		);

		assert_eq!(
			ActivationEvent::EventActivationEvent::FromStr(
				"onCommand:test.command"
			)
			.unwrap(),
			ActivationEvent::EventActivationEvent::Command(
				"test.command".to_string()
			)
		);

		assert_eq!(
			ActivationEvent::EventActivationEvent::FromStr("onLanguage:rust")
				.unwrap(),
			ActivationEvent::EventActivationEvent::Language("rust".to_string())
		);
	}

	#[test]
	fn test_activation_event_to_string() {
		assert_eq!(ActivationEvent::EventActivationEvent::Star.ToString(), "*");

		assert_eq!(
			ActivationEvent::EventActivationEvent::Command("test".to_string())
				.ToString(),
			"onCommand:test"
		);

		assert_eq!(
			ActivationEvent::EventActivationEvent::Language("rust".to_string())
				.ToString(),
			"onLanguage:rust"
		);
	}

	#[test]
	fn test_activation_context_default() {
		let context = ActivationContext::EngineActivationContext::default();

		assert!(context.workspace_path.is_none());

		assert!(context.current_file.is_none());

		assert!(!context.active_editor);
	}

	#[test]
	fn test_wildcard_matching() {
		assert!(WildMatch::EngineWildMatch::new("*").matches("anything"));

		let matcher = WildMatch::EngineWildMatch::new("prefix*");

		assert!(matcher.matches("prefix_suffix"));

		assert!(!matcher.matches("noprefix_suffix"));

		let matcher = WildMatch::EngineWildMatch::new("*suffix");

		assert!(matcher.matches("prefix_suffix"));

		assert!(!matcher.matches("prefix_suffix_not"));
	}

	use crate::Host::Runtime::Activation::{
		Engine::{ActivationContext, WildMatch},
		Event::ActivationEvent,
	};
}

//! # Host::Activation::Test: the activation tests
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
	use crate::Host::Activation::{
		ActivationContext,
		ActivationEvent,
		WildMatch,
	};

	#[test]
	fn test_activation_event_parsing() {
		let event = ActivationEvent::ActivationEvent::FromStr("*").unwrap();

		assert_eq!(event, ActivationEvent::ActivationEvent::Star);

		let event =
			ActivationEvent::ActivationEvent::FromStr("onCommand:test.command")
				.unwrap();

		assert_eq!(
			event,

			ActivationEvent::ActivationEvent::Command(
				"test.command".to_string()
			)
		);

		let event =
			ActivationEvent::ActivationEvent::FromStr("onLanguage:rust")
				.unwrap();

		assert_eq!(
			event,

			ActivationEvent::ActivationEvent::Language("rust".to_string())
		);
	}

	#[test]
	fn test_activation_event_to_string() {
		assert_eq!(ActivationEvent::ActivationEvent::Star.ToString(), "*");

		assert_eq!(
			ActivationEvent::ActivationEvent::Command("test".to_string())
				.ToString(),

			"onCommand:test"
		);

		assert_eq!(
			ActivationEvent::ActivationEvent::Language("rust".to_string())
				.ToString(),

			"onLanguage:rust"
		);
	}

	#[test]
	fn test_activation_context_default() {
		let context = ActivationContext::ActivationContext::default();

		assert!(context.workspace_path.is_none());

		assert!(context.current_file.is_none());

		assert!(!context.active_editor);
	}

	#[test]
	fn test_wildcard_matching() {
		let matcher = WildMatch::WildMatch::new("*");

		assert!(matcher.matches("anything"));

		let matcher = WildMatch::WildMatch::new("prefix*");

		assert!(matcher.matches("prefix_suffix"));

		assert!(!matcher.matches("noprefix_suffix"));

		let matcher = WildMatch::WildMatch::new("*suffix");

		assert!(matcher.matches("prefix_suffix"));

		assert!(!matcher.matches("prefix_suffix_not"));
	}
}

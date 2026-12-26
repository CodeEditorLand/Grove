//! # VSCode::CommandSurface::DebugNamespace::Test: DebugNamespace tests
//!
//! ## Contract
//!
//! - Covers debug provider registration/disposal and missing-transport
//!   refusals.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here talks to a live Mountain host.

#[cfg(test)]
mod Test {
	#[test]
	fn RegisterDebugProviderStoresAndDisposes() {
		let Namespace = DebugNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Registration = Namespace.RegisterDebugConfigurationProvider("node");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Registration.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}

	#[test]
	fn StartAndStopDebuggingWithoutTransportRefuse() {
		let Namespace = DebugNamespace::new();

		assert!(
			Namespace
				.StartDebugging(serde_json::json!({ "type": "node" }))
				.is_err()
		);

		assert!(Namespace.StopDebugging().is_err());
	}

	use crate::API::VSCode::CommandSurface::DebugNamespace::Struct as DebugNamespace;
}

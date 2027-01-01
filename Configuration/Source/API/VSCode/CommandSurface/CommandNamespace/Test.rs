//! # VSCode::CommandSurface::CommandNamespace::Test: command tests
//!
//! ## Contract
//!
//! - Covers local callback execution, shared registry across clones, local
//!   error propagation and missing-transport refusal.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here talks to a live Mountain host.

#[cfg(test)]
mod Test {
	/// A locally registered command executes its callback and deserializes
	/// the result, with no transport wired.
	#[tokio::test]
	async fn test_register_command_executes_local_callback() {
		let Commands = CommandNamespace::new();

		Commands
			.RegisterCommand(
				"math.add".to_string(),

				Box::new(|args| {
					let B = args
						.get(1)
						.and_then(serde_json::Value::as_u64)
						.unwrap_or(0);

					Ok(json!(
						args.first()
							.and_then(serde_json::Value::as_u64)
							.unwrap_or(0)
							+ B
					))
				}),
			)
			.unwrap();

		let Result:u64 = Commands
			.ExecuteCommand("math.add".to_string(), vec![json!(2), json!(3)])
			.await
			.unwrap();

		assert_eq!(Result, 5);
	}

	/// The local registry is shared across clones of the namespace.
	#[tokio::test]
	async fn test_register_command_shares_registry_across_clones() {
		let Commands = CommandNamespace::new();

		Commands
			.clone()
			.RegisterCommand(
				"echo".to_string(),

				Box::new(|args| Ok(json!(args))),
			)
			.unwrap();

		let Result:serde_json::Value = Commands
			.ExecuteCommand("echo".to_string(), vec![json!("hi")])
			.await
			.unwrap();

		assert_eq!(Result, json!(["hi"]));
	}

	/// A callback error propagates unchanged out of `ExecuteCommand`.
	#[tokio::test]
	async fn test_local_command_error_propagates() {
		let Commands = CommandNamespace::new();

		Commands
			.RegisterCommand(
				"fail".to_string(),

				Box::new(|_| Err("boom".to_string())),
			)
			.unwrap();

		let Err(Error) = Commands
			.ExecuteCommand::<serde_json::Value>("fail".to_string(), vec![])
			.await
		else {
			panic!("a failing local callback must surface an error");
		};

		assert_eq!(Error, "boom");
	}

	/// The local registry lists ids in sorted order and unregisters only the
	/// named command.
	#[tokio::test]
	async fn test_registry_lists_sorted_and_unregisters_one() {
		let Commands = CommandNamespace::new();

		for ID in ["zeta", "alpha", "middle"] {
			Commands
				.RegisterCommand(
					ID.to_string(),

					Box::new(|_| Ok(json!("registered"))),
				)
				.unwrap();
		}

		assert_eq!(Commands.GetCommands(), vec!["alpha", "middle", "zeta"]);

		assert!(Commands.UnregisterCommand("middle"));

		assert!(!Commands.UnregisterCommand("missing"));

		assert_eq!(Commands.GetCommands(), vec!["alpha", "zeta"]);
	}

	/// An unregistered command with no transport still fails rather than
	/// pretending it reached the editor.
	#[tokio::test]
	async fn test_unregistered_command_without_transport_errors() {
		let Commands = CommandNamespace::new();

		let Err(Error) = Commands
			.ExecuteCommand::<serde_json::Value>("missing".to_string(), vec![])
			.await
		else {
			panic!("execute without transport or callback must fail");
		};

		assert!(
			Error.contains("No transport - cannot execute command: missing")
		);
	}

	use serde_json::json;

	use crate::API::VSCode::CommandSurface::CommandNamespace::{
		Contract::CommandCallback::ContractCommandCallback as CommandCallback,
		CommandSurfaceCommandNamespace as CommandNamespace,
	};
}

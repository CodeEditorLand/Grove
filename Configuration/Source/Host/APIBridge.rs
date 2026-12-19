//! # Host::APIBridge: the VS Code API bridge
//!
//! ## Contract
//!
//! - `APIBridgeImpl::new() -> Self`: builds an empty bridge, runs
//!   `RegisterBuiltinMethods` and returns it.
//! - `RegisterMethod(<Name>, <Description>, <Parameters>, <Returns>,
//!   <IsAsync>, <Handler>) -> Result<()>`: inserts or replaces the method,
//!   logging a warning when the name exists.
//! - `CreateContext(<ExtensionId>) -> Result<APIContext>`: creates a context
//!   with a fresh UUID id and updates `active_contexts`.
//! - `Call(<APICallRequest>) -> Result<APICallResponse>`: returns
//!   `success: false` for an unknown method; otherwise dispatches to the
//!   registered handler and maps its result into the response.
//! - `MUST` update `APIStats::total_calls`, `successful_calls` and
//!   `avg_latency_us` for every call that reaches `ExecuteMethod`.
//! - Refuses a call to an unregistered method when `api_methods` lacks the
//!   name (mechanism: `match` returning an error response).
//! - Refuses a method with no handler when `ExecuteMethod` finds
//!   `handler: None` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `RegisterBuiltinMethods` only logs; no VS Code API method is registered.
//! - `Call` increments `successful_calls` even when the handler returns
//!   `Err`; `failed_calls` is never incremented.
//! - `UpdateContext` does not refresh `active_contexts`.

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::dev_log;

/// API call request from an extension
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct APICallRequest {
	/// Extension ID
	pub extension_id:String,

	/// API method being called
	pub api_method:String,

	/// Function arguments
	pub arguments:Vec<serde_json::Value>,

	/// Correlation ID for async calls
	pub correlation_id:Option<String>,
}

/// API call response to an extension
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct APICallResponse {
	/// Success flag
	pub success:bool,

	/// Response data
	pub data:Option<serde_json::Value>,

	/// Error message (if failed)
	pub error:Option<String>,

	/// Correlation ID (echoed from request)
	pub correlation_id:Option<String>,
}

/// VS Code API call representation
pub struct APICall {
	/// Extension ID
	extension_id:String,

	/// API method
	api_method:String,

	/// Arguments
	arguments:Vec<serde_json::Value>,

	/// Timestamp
	timestamp:u64,
}

/// API method registration
pub struct APIMethodInfo {
	/// Method name
	name:String,

	/// Description
	description:String,

	/// Parameters schema (JSON Schema)
	parameters:Option<serde_json::Value>,

	/// Return type schema (JSON Schema)
	returns:Option<serde_json::Value>,

	/// Whether this method is async
	is_async:bool,

	/// Call count
	call_count:u64,

	/// Total execution time in microseconds
	total_time_us:u64,

	/// Registered handler function
	handler: Option<
		Arc<
			dyn Fn(&str, &[serde_json::Value]) -> Result<serde_json::Value>
				+ Send
				+ Sync,
		>,
	>,
}

/// VS Code API bridge for Grove
pub struct APIBridgeImpl {
	/// Registered API methods
	api_methods:Arc<BBTreeMap<String, APIMethodInfo>>,

	/// API call statistics
	stats:Arc<RwLock<APIStats>>,

	/// Active API contexts
	contexts:Arc<BBTreeMap<String, APIContext>>,
}

/// API statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct APIStats {
	/// Total number of API calls
	pub total_calls:u64,

	/// Number of successful calls
	pub successful_calls:u64,

	/// Number of failed calls
	pub failed_calls:u64,

	/// Average latency in microseconds
	pub avg_latency_us:u64,

	/// Number of active contexts
	pub active_contexts:usize,
}

/// API context representing an extension's API session
#[derive(Debug, Clone)]
pub struct APIContext {
	/// Extension ID
	pub extension_id:String,

	/// Context ID
	pub context_id:String,

	/// Workspace folder
	pub workspace_folder:Option<String>,

	/// Active editor
	pub active_editor:Option<String>,

	/// Selection ranges
	pub selections:Vec<Selection>,

	/// Context creation timestamp
	pub created_at:u64,
}

/// Text selection range
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Selection {
	/// Starting line number (0-based)
	pub start_line:u32,

	/// Starting character offset (0-based)
	pub start_character:u32,

	/// Ending line number (0-based)
	pub end_line:u32,

	/// Ending character offset (0-based)
	pub end_character:u32,
}

impl Default for Selection {
	fn default() -> Self {
		Self { end_character:0, end_line:0, start_character:0, start_line:0 }
	}
}

impl APIBridgeImpl {
	/// Create a new API bridge
	pub fn new() -> Self {
		let bridge = Self {
			api_methods:Arc::new(BBTreeMap::new()),

			contexts:Arc::new(BBTreeMap::new()),

			stats:Arc::new(RwLock::new(APIStats::default())),
		};

		bridge.RegisterBuiltinMethods();

		bridge
	}

	/// Register built-in VS Code API methods
	fn RegisterBuiltinMethods(&self) {
		// This would register all the VS Code API methods
		// For now, we just demonstrate a few examples

		// Example: commands.registerCommand
		// Example: window.showInformationMessage
		// Example: workspace.getConfiguration
		// etc.

		dev_log!("extensions", "Registered built-in VS Code API methods");
	}

	/// Register a custom API method
	pub async fn RegisterMethod(
		&self,

		name:&str,

		description:&str,

		parameters:Option<serde_json::Value>,

		returns:Option<serde_json::Value>,

		is_async:bool,

		handler:Option<
			Arc<
				dyn Fn(&str, &[serde_json::Value]) -> Result<serde_json::Value>
					+ Send
					+ Sync,
			>,
		>,
	) -> Result<()> {
		if self.api_methods.contains_key(name) {
			dev_log!(
				"extensions",
				"warn: API method already registered: {}",
				name
			);
		}

		let _ = self.api_methods.insert(
			name.to_string(),
			APIMethodInfo {
				call_count:0,
				description:description.to_string(),
				handler,
				is_async,
				name:name.to_string(),
				parameters,
				returns,
				total_time_us:0,
			},
		);

		dev_log!("extensions", "Registered API method: {}", name);

		Ok(())
	}

	/// Create an API context for an extension
	pub async fn CreateContext(&self, extension_id:&str) -> Result<APIContext> {
		let context_id = format!("{}-{}", extension_id, uuid::Uuid::new_v4());

		let context = APIContext {
			active_editor:None,

			context_id:context_id.clone(),

			created_at:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),

			extension_id:extension_id.to_string(),

			selections:Vec::new(),

			workspace_folder:None,
		};

		let _ = self.contexts.insert(context_id.clone(), context.clone());

		// Update stats
		let mut Active = 0usize;

		let _ = self.contexts.scan::<String, ()>(.., |_, _| {
			Active += 1;

			std::ops::ControlFlow::Continue(())
		});

		let mut stats = self.stats.write().await;

		stats.active_contexts = Active;

		dev_log!(
			"extensions",
			"Created API context for extension: {}",
			extension_id
		);

		Ok(context)
	}

	/// Get an API context
	pub async fn GetContext(&self, context_id:&str) -> Option<APIContext> {
		self.contexts.get_cloned(context_id)
	}

	/// Update an API context
	pub async fn UpdateContext(&self, context:APIContext) -> Result<()> {
		let _ = self.contexts.insert(context.context_id.clone(), context);

		Ok(())
	}

	/// Remove an API context
	pub async fn RemoveContext(&self, context_id:&str) -> Result<bool> {
		let removed = self.contexts.remove(context_id).is_some();

		if removed {
			let mut Active = 0usize;

			let _ = self.contexts.scan::<String, ()>(.., |_, _| {
				Active += 1;

				std::ops::ControlFlow::Continue(())
			});

			let mut stats = self.stats.write().await;

			stats.active_contexts = Active;
		}

		Ok(removed)
	}

	/// Handle an API call from an extension
	pub async fn Call(
		&self,

		request:APICallRequest,
	) -> Result<APICallResponse> {
		let start = std::time::Instant::now();

		dev_log!(
			"extensions",
			"Handling API call: {} from extension {}",
			request.api_method,
			request.extension_id
		);

		// Check if method exists
		let exists = self.api_methods.contains_key(&request.api_method);

		if !exists {
			return Ok(APICallResponse {
				correlation_id:request.correlation_id,
				data:None,
				error:Some(format!(
					"API method not found: {}",
					request.api_method
				)),
				success:false,
			});
		}

		// Execute the registered handler for the method.
		let result = self
			.ExecuteMethod(
				&request.extension_id,
				&request.api_method,
				&request.arguments,
			)
			.await;

		let elapsed_us = start.elapsed().as_micros() as u64;

		// Update statistics
		let mut stats = self.stats.write().await;

		stats.total_calls += 1;

		if exists {
			stats.successful_calls += 1;

			// Update average latency
			stats.avg_latency_us = (stats.avg_latency_us
				* (stats.successful_calls - 1)
				+ elapsed_us)
				/ stats.successful_calls;
		}

		// Update method statistics
		{
			self.api_methods.update(&request.api_method, |_, method| {
				method.call_count += 1;

				method.total_time_us += elapsed_us;
			});
		}

		dev_log!(
			"extensions",
			"API call {} completed in {}µs",
			request.api_method,
			elapsed_us
		);

		match result {
			Ok(data) => {
				Ok(APICallResponse {
					correlation_id:request.correlation_id,
					data:Some(data),
					error:None,
					success:true,
				})
			},

			Err(e) => {
				Ok(APICallResponse {
					correlation_id:request.correlation_id,
					data:None,
					error:Some(e.to_string()),
					success:false,
				})
			},
		}
	}

	/// Execute an API method by dispatching to its registered handler.
	async fn ExecuteMethod(
		&self,

		extension_id:&str,

		method_name:&str,

		arguments:&[serde_json::Value],
	) -> Result<serde_json::Value> {
		self.api_methods
			.read(method_name, |_, method_info| {
				match &method_info.handler {
					Some(handler) => handler(extension_id, arguments),

					None => {
						Err(anyhow::anyhow!(
							"Method '{}' has no handler",
							method_name
						))
					},
				}
			})
			.unwrap_or_else(|| {
				Err(anyhow::anyhow!("Method not registered: {}", method_name))
			})
	}

	/// Get API statistics
	pub async fn stats(&self) -> APIStats { self.stats.read().await.clone() }

	/// Get registered API methods
	pub async fn GetMethods(&self) -> Vec<APIMethodInfo> {
		let mut Methods = Vec::new();

		let _ = self.api_methods.scan::<String, ()>(.., |_, m| {
			Methods.push(APIMethodInfo {
				call_count:m.call_count,
				description:m.description.clone(),
				handler:m.handler.clone(),
				is_async:m.is_async,
				name:m.name.clone(),
				parameters:m.parameters.clone(),
				returns:m.returns.clone(),
				total_time_us:m.total_time_us,
			});

			std::ops::ControlFlow::Continue(())
		});

		Methods
	}

	/// Unregister an API method
	pub async fn UnregisterMethod(&self, name:&str) -> Result<bool> {
		let removed = self.api_methods.remove(name).is_some();

		if removed {
			dev_log!("extensions", "Unregistered API method: {}", name);
		}

		Ok(removed)
	}
}

impl Default for APIBridgeImpl {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[tokio::test]
	async fn test_api_bridge_creation() {
		let bridge = APIBridgeImpl::new();

		let stats = bridge.stats().await;

		assert_eq!(stats.total_calls, 0);

		assert_eq!(stats.successful_calls, 0);
	}

	#[tokio::test]
	async fn test_context_creation() {
		let bridge = APIBridgeImpl::new();

		let context = bridge.CreateContext("test.ext").await.unwrap();

		assert_eq!(context.extension_id, "test.ext");

		assert!(!context.context_id.is_empty());
	}

	#[tokio::test]
	async fn test_method_registration() {
		let bridge = APIBridgeImpl::new();

		let result:Result<()> = bridge
			.RegisterMethod(
				"test.method",
				"Test method",
				None,
				None,
				false,
				None,
			)
			.await;

		assert!(result.is_ok());

		let methods:Vec<APIMethodInfo> = bridge.GetMethods().await;

		assert!(methods.iter().any(|m| m.name == "test.method"));
	}

	#[tokio::test]
	async fn test_api_call_request() {
		let request = APICallRequest {
			api_method:"test.method".to_string(),

			arguments:vec![serde_json::json!("arg1")],

			correlation_id:Some("test-id".to_string()),

			extension_id:"test.ext".to_string(),
		};

		assert_eq!(request.extension_id, "test.ext");

		assert_eq!(request.api_method, "test.method");

		assert_eq!(request.arguments.len(), 1);
	}

	#[test]
	fn test_selection_default() {
		let selection = Selection::default();

		assert_eq!(selection.start_line, 0);

		assert_eq!(selection.end_line, 0);
	}
}

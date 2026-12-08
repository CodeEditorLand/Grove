//! # Common Transport Adapter
//!
//! Adapter that bridges Grove's transport implementations to the Common
//! `TransportStrategy` trait defined in the Common crate.
//!
//! This adapter allows Grove's existing `GRPCTransport::Struct`,
//! `IPCTransportImpl`, and `WASMTransportImpl` to be used through the unified
//! Common transport interface, enabling transport-agnostic code in the
//! application.

use std::{collections::HashMap, sync::Arc, time::Duration};

use async_trait::async_trait;
use CommonLibrary::{
	Environment::Environment,
	Transport::{
		Request::Struct,
		Response::Struct,
		TransportCapabilities,
		TransportConfig,
		TransportError,
		TransportMetrics,
		TransportStrategy,
		TransportType as CommonTransportType,
	},
};

use crate::Transport::{
	GRPCTransport::Struct as GrovegRPCTransport,
	IPCTransport::IPCTransportError,
	IPCTransportImpl as GroveIPCTransport,
	Transport as GroveTransport,
	TransportConfig as GroveTransportConfig,
	TransportStats as GroveTransportStats,
	TransportStrategy as GroveTransportStrategy,
	TransportType as GroveTransportType,
	WASMTransport::WASMTransportError,
	WASMTransportImpl as GroveWASMTransport,
};

/// Adapter that wraps a Grove `Transport` enum and presents it as a Common
/// `TransportStrategy`.
///
/// This is the bridge between the Common abstraction layer and Grove's concrete
/// transport implementations. It translates between the Common DTOs
/// (`UnifiedRequest`, `UnifiedResponse`, `TransportError`) and Grove's types
/// (`TransportMessage`, `TransportStats`, etc.).
///
/// # Usage
///
/// ```rust,ignore
/// use common_common::transport::TransportStrategy;
///
/// let grove_transport = Transport::gRPC(GRPCTransport::Struct::New("127.0.0.1:50050")?);
/// let adapter = TransportAdapter::new(grove_transport).await?;
///
/// // Now use through Common trait
/// let request = UnifiedRequest::new("fileSystem.readFile")
///     .with_payload(serde_json::to_vec(&params)?);
/// let response = adapter.send_request(request).await?;
/// ```
#[derive(Clone, Debug)]
pub struct TransportAdapter {
	/// The underlying Grove transport (wrapped in Arc for thread sharing)
	transport:Arc<GroveTransport>,

	/// Grove-side transport configuration
	config:GroveTransportConfig,

	/// Common-library TransportConfig view (built from grove config at
	/// construction)
	common_config:TransportConfig,

	/// Correlation ID generator (use default UUID generator)
	correlation_generator:fn() -> String,

	/// Count of fire-and-forget notifications sent via send_notification.
	notifications_sent:Arc<std::sync::atomic::AtomicU64>,

	/// Most recent successful round-trip latency, in milliseconds. `0` is the
	/// "no sample yet" sentinel, never a measurement: a real sub-millisecond
	/// exchange is recorded as `1` so the dashboard can tell "fast" from
	/// "not observed". Shared across clones of this adapter.
	last_latency_ms:Arc<std::sync::atomic::AtomicU64>,
}

impl TransportAdapter {
	/// Creates a new `TransportAdapter` from a Grove `Transport`.
	///
	/// # Parameters
	///
	/// * `transport` - The Grove transport to wrap
	///
	/// # Returns
	///
	/// A new `TransportAdapter` ready for use as a Common `TransportStrategy`.
	pub fn new(transport:GroveTransport) -> Self {
		let Config = GroveTransportConfig::default();

		let CommonConfig = Self::BuildCommonConfig(&Config);

		Self {
			transport:Arc::new(transport),

			config:Config,

			common_config:CommonConfig,

			correlation_generator:|| uuid::Uuid::new_v4().to_string(),

			notifications_sent:Arc::new(std::sync::atomic::AtomicU64::new(0)),

			last_latency_ms:Arc::new(std::sync::atomic::AtomicU64::new(0)),
		}
	}

	/// Creates a new `TransportAdapter` with custom configuration.
	pub fn with_config(
		transport:GroveTransport,

		config:GroveTransportConfig,
	) -> Self {
		let CommonConfig = Self::BuildCommonConfig(&config);

		Self {
			transport:Arc::new(transport),

			config,

			common_config:CommonConfig,

			correlation_generator:|| uuid::Uuid::new_v4().to_string(),

			notifications_sent:Arc::new(std::sync::atomic::AtomicU64::new(0)),

			last_latency_ms:Arc::new(std::sync::atomic::AtomicU64::new(0)),
		}
	}

	/// Builds a `CommonLibrary::Transport::TransportConfig` from a
	/// `GroveTransportConfig`, mapping the overlapping fields.
	fn BuildCommonConfig(Grove:&GroveTransportConfig) -> TransportConfig {
		TransportConfig {
			DefaultTimeout:Grove.RequestTimeout,

			MaximumRetries:Grove.MaximumRetries,

			RetryBaseDelay:Grove.RetryDelay,

			RetryMaximumDelay:Grove.RetryDelay * 10,

			RetryJitterEnabled:true,

			CircuitBreakerFailureThreshold:5,

			CircuitBreakerResetTimeout:Duration::from_secs(30),

			HealthChecksEnabled:true,

			HealthCheckInterval:Grove.KeepaliveInterval,

			MetricsEnabled:true,

			TransportConfigurations:HashMap::new(),
			..TransportConfig::default()
		}
	}

	/// Gets the underlying Grove transport.
	pub fn grove_transport(&self) -> &GroveTransport { &self.transport }

	/// Gets the Grove-side transport configuration.
	pub fn config(&self) -> &GroveTransportConfig { &self.config }

	/// Converts a Grove `TransportType` to a Common `TransportType`.
	fn translate_transport_type(
		grove_type:GroveTransportType,
	) -> CommonTransportType {
		match grove_type {
			GroveTransportType::gRPC => CommonTransportType::gRPC,

			GroveTransportType::IPC => CommonTransportType::IPC,

			GroveTransportType::WASM => CommonTransportType::WASM,

			GroveTransportType::Unknown => CommonTransportType::Unknown,
		}
	}

	/// Converts a Grove `TransportStats` to a Common `TransportMetrics`.
	fn translate_metrics(
		stats:GroveTransportStats,

		notifications_sent:u64,
	) -> TransportMetrics {
		TransportMetrics {
			requests_total:stats.messages_sent + stats.messages_received,

			requests_successful:stats.messages_received, /* Assume received =
			                                              * successful for
			                                              * now */

			requests_failed:stats.errors,

			notifications_sent,

			connections_established:1, // Assume 1 connection

			connection_failures:if stats.errors > 0 { 1 } else { 0 },

			bytes_sent:stats.bytes_sent,

			bytes_received:stats.bytes_received,

			circuit_breaker_state:1, // Assume closed (1)

			latency_ms_histogram:stats.avg_latency_us.map(|us| {
				(1, us as f64 / 1000.0, (us as f64 / 1000.0).powi(2))
			}),

			active_connections:1,

			pending_requests:0,
		}
	}

	/// Records one latency sample from the async request/response path.
	///
	/// Only a successful exchange contributes a sample. A failed, cancelled or
	/// closed-transport exchange leaves the previous good sample untouched:
	/// a failure must never fabricate a faster or slower latency reading.
	fn record_latency(&self, Started:std::time::Instant, Succeeded:bool) {
		if !Succeeded {
			return;
		}

		let RawMillis = u64::try_from(Started.elapsed().as_millis())
			.unwrap_or_else(|_| {
				tracing::warn!(
					"Grove transport latency exceeded u64 milliseconds; \
					 clamping sample"
				);

				u64::MAX
			});

		// `0` is reserved for "no sample yet"; a sub-millisecond exchange is
		// still a fast sample and must not look like an empty metric.
		let Sample = RawMillis.max(1);

		self.last_latency_ms.store(Sample, std::sync::atomic::Ordering::SeqCst);
	}
}

#[async_trait]
impl TransportStrategy for TransportAdapter {
	async fn connect(&mut self) -> Result<(), TransportError> {
		self.transport.connect().await.map_err(|e| {
			TransportError::connection(format!(
				"Failed to connect transport: {}",
				e
			))
			.with_transport_type("grove")
		})
	}

	async fn disconnect(&mut self) -> Result<(), TransportError> {
		self.transport.close().await.map_err(|e| {
			TransportError::connection(format!(
				"Failed to disconnect transport: {}",
				e
			))
			.with_transport_type("grove")
		})
	}

	async fn send_request(
		&mut self,

		request:Request::Struct,
	) -> Result<Response::Struct, TransportError> {
		// Validate request
		request.validate().map_err(|e| {
			TransportError::invalid_request(format!("Invalid request: {}", e))
				.with_transport_type("grove")
		})?;

		// Determine timeout
		let timeout = request
			.timeout_ms()
			.map(std::time::Duration::from_millis)
			.unwrap_or(self.config.request_timeout);

		// Serialize request as a JSON envelope: {"method": method, "payload":
		// base64(payload)} so the receiver can dispatch to the right handler by
		// method name.
		let payload_b64 = base64::Engine::encode(
			&base64::engine::general_purpose::STANDARD,
			&request.payload,
		);

		let envelope = serde_json::json!({
			"method": request.method,
			"correlationId": request.correlation_id,
			"payload": payload_b64,
		});

		let request_data = serde_json::to_vec(&envelope).map_err(|e| {
			TransportError::serialization(format!(
				"envelope serialisation: {}",
				e
			))
			.with_transport_type("grove")
		})?;

		let Started = std::time::Instant::now();

		let result =
			self.transport.send(&request_data).await.map_err(|e| {
				TransportError::from(e).with_transport_type("grove")
			});

		// Async stats path: a successful exchange is the only source of a
		// latency sample. Failures keep the last good sample (if any).
		self.record_latency(Started, result.is_ok());

		if result.is_err() && !self.is_connected() {
			tracing::warn!(
				"Grove transport is closed; latency metric keeps its last \
				 sample"
			);
		}

		// Build response
		match result {
			Ok(response_bytes) => {
				let correlation_id = request
					.correlation_id
					.unwrap_or_else(|| (self.correlation_generator)());

				Ok(Response::Struct::success(correlation_id, response_bytes))
			},

			Err(e) => {
				let correlation_id = request
					.correlation_id
					.unwrap_or_else(|| (self.correlation_generator)());

				Ok(Response::Struct::from_transport_error(correlation_id, &e))
			},
		}
	}

	async fn send_notification(
		&mut self,

		notification:Request::Struct,
	) -> Result<(), TransportError> {
		notification.validate().map_err(|e| {
			TransportError::invalid_request(format!(
				"Invalid notification: {}",
				e
			))
			.with_transport_type("grove")
		})?;

		// Serialize notification
		let mut data = Vec::new();

		data.extend_from_slice(&notification.payload);

		let result =
			self.transport.send_no_response(&data).await.map_err(|e| {
				TransportError::from(e).with_transport_type("grove")
			});

		if result.is_ok() {
			self.notifications_sent
				.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
		}

		result
	}

	fn stream_events(
		&self,
	) -> std::result::Result<
		futures::stream::BoxStream<'static, Response::Struct>,
		TransportError,
	> {
		// Grove transports currently don't support streaming in the same way.
		// This would need to be implemented if any transport supports server
		// push.
		Err(TransportError::not_supported(
			"Streaming not implemented in Grove transports",
		))
	}

	fn is_connected(&self) -> bool {
		// Unfortunately Grove's `is_connected` requires `&self`, not `&self`
		// with interior mutability? Let's check the trait again - it
		// takes `&self` which is fine. But `Transport` enum's
		// `is_connected` method takes `&self`, which is also fine.
		// However, we have `Arc<Transport>`, so we can call it.
		// Wait, `Transport` enum's `is_connected` method is defined on `&self`
		// and doesn't require mut. But we have `transport:
		// Arc<GroveTransport>`, we can call `self.transport.
		// is_connected()`. But in the method signature above we
		// have `self.transport` as `Arc<GroveTransport>`, not
		// `&GroveTransport`. We need to deref.
		// Let's check: `self.transport.is_connected()` should work because
		// `Arc<GroveTransport>` derefs to `GroveTransport`. But `is_connected`
		// takes `&self`. `Arc` deref to `T`, so `&self.transport` is
		// `&&GroveTransport`, that's fine. Actually
		// `self.transport.is_connected()` means we're calling
		// `is_connected` on `Arc<GroveTransport>`, which uses deref coercion to
		// call `is_connected` on `&GroveTransport`? Let's think:
		// `Arc<T>` implements `Deref<Target = T>`, so `&Arc<T>` can be
		// used as `&T`. But here we have `self.transport` which is
		// `Arc<GroveTransport>`, not `&Arc<...>`. So we need to either
		// do `(&*self.transport).is_connected()` or simply
		// `self.transport.is_connected()` doesn't work because `is_connected`
		// expects `&self` and we have an owned `Arc`. Actually `Arc<T>`
		// does not automatically deref to `&T` when you have an owned
		// `Arc`. You need to pass a reference: `(&*self.transport).
		// is_connected()`. So I'll fix: `(&*self.transport).
		// is_connected()`
		(&*self.transport).is_connected()
	}

	fn latency_ms(&self) -> u64 {
		let Sample =
			self.last_latency_ms.load(std::sync::atomic::Ordering::SeqCst);

		if Sample == 0 {
			// No async stats sample has been recorded yet. `0` is a documented
			// "no sample" sentinel, not a claim that the transport is fast:
			// real samples are clamped to at least 1 ms.
			tracing::warn!(
				"Grove latency requested before any successful sample; \
				 returning 0 (no sample)"
			);

			0
		} else {
			Sample
		}
	}

	fn transport_type(&self) -> CommonTransportType {
		let grove_type = self.transport.transport_type();

		Self::translate_transport_type(grove_type)
	}

	fn config(&self) -> &TransportConfig {
		// common_config is built from GroveTransportConfig at construction time
		// via TransportAdapter::BuildCommonConfig.
		&self.common_config
	}

	fn supports_streaming(&self) -> bool {
		// Grove's transports don't support streaming currently
		false
	}

	fn capabilities(&self) -> TransportCapabilities {
		TransportCapabilities {
			max_message_size:1024 * 1024, // 1MB

			supports_request_response:true,

			supports_server_streaming:false,

			supports_client_streaming:false,

			supports_bidirectional_streaming:false,

			supports_notifications:true,

			// The activation semaphore is clamped to this ceiling, so the
			// advertised concurrency and the mechanism behind it share one
			// number. A host configured with a smaller capacity runs fewer
			// guests; this value is the most it can ever run at once.
			max_concurrent:crate::Host::MAX_CONCURRENT_ACTIVATIONS,

			requires_network:self.transport.transport_type()
				!= GroveTransportType::IPC,

			supports_encryption:false,

			supports_compression:false,
		}
	}

	fn metrics(&self) -> TransportMetrics {
		// Grove transport stats are async; the sync notifications_sent counter
		// is the only metric we can read without blocking.
		let mut m = TransportMetrics::new();

		m.notifications_sent =
			self.notifications_sent.load(std::sync::atomic::Ordering::Relaxed);

		m
	}
}

// --- Grove -> Common error classification --------------------------------
//
// Common's `TransportErrorCode` has no cancellation variant, so a
// cancellation is tagged in the public `Context` map under `kind`. Callers
// must read that key before treating an `InternalError` as a real fault.
const ERROR_KIND_KEY:&str = "kind";

/// Deadline exceeded: a real timeout, retryable in Common.
fn timeout(Message:impl Into<String>) -> TransportError {
	TransportError::Timeout(Message)
		.WithContext(ERROR_KIND_KEY, "timeout")
		.WithTransportKind("grove")
}

/// The caller or the peer ended the exchange. Common has no cancellation
/// code, so the `kind` context key is the distinguishing signal.
fn canceled(Message:impl Into<String>) -> TransportError {
	TransportError::New(
		CommonLibrary::Transport::TransportStrategy::TransportErrorCode::InternalError,

		Message,
	)
	.WithContext(ERROR_KIND_KEY, "canceled")
	.WithTransportKind("grove")
}

/// A genuine internal fault (unknown variant or corrupted state).
fn internal(Message:impl Into<String>) -> TransportError {
	TransportError::Internal(Message)
		.WithContext(ERROR_KIND_KEY, "internal")
		.WithTransportKind("grove")
}

/// Connection fault, including a transport that has already been closed.
fn connection(Message:impl Into<String>) -> TransportError {
	TransportError::Connection(Message)
		.WithContext(ERROR_KIND_KEY, "connection")
		.WithTransportKind("grove")
}

/// None of Grove's error enums has a `Canceled` variant: cancellation arrives
/// as free-form text from the RPC/dispose path. Keep the probe narrow so an
/// internal fault is not relabelled by an incidental word.
fn message_is_canceled(Message:&str) -> bool {
	let Lower = Message.to_ascii_lowercase();

	Lower.contains("canceled")
		|| Lower.contains("cancelled")
		|| Lower.contains("disposed")
}

/// An unknown kind warns, then degrades to `internal`; it is never flattened
/// into a success or into a more specific known variant.
fn unknown(Kind:&str, Message:&str) -> TransportError {
	tracing::warn!(
		"Unclassified Grove transport error kind '{}': {}",
		Kind,
		Message
	);

	internal(format!("{} transport error: {}", Kind, Message))
}

// Implement conversion from Grove's gRPC TransportError to Common's
// TransportError
impl From<crate::Transport::GRPCTransport::gRPCTransportError>
	for TransportError
{
	fn from(err:crate::Transport::GRPCTransport::gRPCTransportError) -> Self {
		match err {
			crate::Transport::GRPCTransport::gRPCTransportError::Timeout => {
				timeout("gRPC operation timed out")
			},

			crate::Transport::GRPCTransport::gRPCTransportError::ConnectionFailed(msg) => {
				connection(msg)
			},

			crate::Transport::GRPCTransport::gRPCTransportError::NotConnected => {
				connection("gRPC transport is closed")
			},

			crate::Transport::GRPCTransport::gRPCTransportError::SendFailed(msg)

			| crate::Transport::GRPCTransport::gRPCTransportError::ReceiveFailed(msg)

			| crate::Transport::GRPCTransport::gRPCTransportError::Error(msg) => {
				if message_is_canceled(&msg) {
					canceled(msg)
				} else {
					internal(format!("gRPC transport error: {}", msg))
				}
			},

			// Catch-all LAST: a future variant is reported as unknown rather
			// than silently mislabelled as a known kind.
			Other => unknown("gRPC", &Other.to_string()),
		}
	}
}

// IPC transport errors -> Common errors; timeout and cancellation stay
// distinguishable from a real internal fault.
impl From<IPCTransportError> for TransportError {
	fn from(err:IPCTransportError) -> Self {
		match err {
			IPCTransportError::Timeout => timeout("IPC operation timed out"),

			IPCTransportError::NotSupported => {
				TransportError::NotSupported(
					"IPC is not supported on this platform",
				)
				.WithTransportKind("grove")
			},

			IPCTransportError::ConnectionFailed(msg)
			| IPCTransportError::SocketError(msg) => connection(msg),

			IPCTransportError::NotConnected => {
				connection("IPC transport is closed")
			},

			IPCTransportError::SendFailed(msg)
			| IPCTransportError::ReceiveFailed(msg)
			| IPCTransportError::CleanupFailed(msg) => {
				if message_is_canceled(&msg) {
					canceled(msg)
				} else {
					internal(format!("IPC transport error: {}", msg))
				}
			},

			// Catch-all LAST: no future variant may become a silent internal.
			Other => unknown("IPC", &Other.to_string()),
		}
	}
}

// WASM transport errors -> Common errors; timeout and cancellation stay
// distinguishable from a real internal fault.
impl From<WASMTransportError> for TransportError {
	fn from(err:WASMTransportError) -> Self {
		match err {
			WASMTransportError::Timeout => timeout("WASM operation timed out"),

			WASMTransportError::InvalidRequest(msg) => {
				TransportError::InvalidRequest(msg).WithTransportKind("grove")
			},

			WASMTransportError::ModuleNotFound(Name) => {
				TransportError::NotFound(format!(
					"WASM module not found: {}",
					Name
				))
				.WithTransportKind("grove")
			},

			WASMTransportError::FunctionNotFound(Name) => {
				TransportError::NotFound(format!(
					"WASM function not found: {}",
					Name
				))
				.WithTransportKind("grove")
			},

			WASMTransportError::NotConnected => {
				connection("WASM transport is closed")
			},

			WASMTransportError::FunctionCallFailed(msg)
			| WASMTransportError::MemoryError(msg)
			| WASMTransportError::RuntimeError(msg)
			| WASMTransportError::CompilationFailed(msg) => {
				if message_is_canceled(&msg) {
					canceled(msg)
				} else {
					internal(format!("WASM transport error: {}", msg))
				}
			},

			// Catch-all LAST: no future variant may become a silent internal.
			Other => unknown("WASM", &Other.to_string()),
		}
	}
}

#[cfg(test)]
mod Test {

	use super::*;

	#[tokio::test]
	async fn test_adapter_creation() {
		let grove_transport = GroveTransport::gRPC(
			GrovegRPCTransport::New("127.0.0.1:50050").unwrap(),
		);

		let adapter = TransportAdapter::new(grove_transport);

		assert_eq!(adapter.transport_type(), CommonTransportType::gRPC);
	}
}

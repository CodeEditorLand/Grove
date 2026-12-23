//! # WASM::MemoryManager: memory allocation and limits
//!
//! ## Contract
//!
//! - `MemoryLimits`: `max_memory_mb`, `initial_memory_mb`, `max_table_size`,
//!   `max_memories`, `max_tables` and `max_instances`; `Default` is 512 MB max,
//!   64 MB initial, table size 1024, 10 memories, 10 tables and 100 instances;
//!   `new(max_memory_mb, initial_memory_mb, max_instances)` sets those three
//!   and keeps the other defaults.
//! - `MemoryLimits::validate() -> Result<()>`: refuses `initial_memory_mb >
//!   max_memory_mb` (mechanism: `Result`); `ValidateRequest(requested_bytes,
//!   current_usage) -> Result<()>`: refuses a sum that overflows `u64` or
//!   exceeds `MaxMemoryBytes` (mechanism: `Result`).
//! - `MemoryManagerImpl`: tracks allocations in a `Vec` and statistics in an
//!   `Arc<MemoryStats>`; `AllocateMemory` refuses a failed `ValidateRequest` or
//!   `allocations.len() >= max_memories` (mechanism: `Result`); `GrowMemory`
//!   refuses a missing allocation or failed validation (mechanism: `Result`);
//!   `DeallocateMemory` returns `Ok(false)` when no allocation matches.
//! - `CanAllocate(requested_bytes)` returns `false` on overflow or when the sum
//!   exceeds the ceiling; `ReserveInitialMemory(instance_id)` books the
//!   configured initial grant without the ceiling check; `reset` clears
//!   allocations, stats and peak usage.
//!
//! ## Limits
//!
//! - Bookkeeping only: it does not allocate or constrain Wasmtime linear
//!   memory; `MemoryLimits::validate` is not called by
//!   `MemoryManagerImpl::new`.
//! - `DeallocateAllForInstance` and `GrowMemory` update `MemoryStats` and peak
//!   usage, but `GrowMemory` does not increment `allocation_count`.
//! - `AllocateMemory` enforces `max_memories` by counting every allocation
//!   record, including the initial reservation.

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use wasmtime::{Memory, MemoryType};

use crate::dev_log;

/// Memory limits for WASM instances
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryLimits {
	/// Maximum memory per instance in MB
	pub max_memory_mb:u64,

	/// Initial memory allocation per instance in MB
	pub initial_memory_mb:u64,

	/// Maximum table size (number of elements)
	pub max_table_size:u32,

	/// Maximum number of memory instances
	pub max_memories:usize,

	/// Maximum number of table instances
	pub max_tables:usize,

	/// Maximum number of instances that can be created
	pub max_instances:usize,
}

impl Default for MemoryLimits {
	fn default() -> Self {
		Self {
			initial_memory_mb:64,

			max_instances:100,

			max_memories:10,

			max_memory_mb:512,

			max_table_size:1024,

			max_tables:10,
		}
	}
}

impl MemoryLimits {
	/// Create custom memory limits
	pub fn new(
		max_memory_mb:u64,

		initial_memory_mb:u64,

		max_instances:usize,
	) -> Self {
		Self {
			initial_memory_mb,

			max_instances,

			max_memory_mb,
			..Default::default()
		}
	}

	/// Convert max memory to bytes
	pub fn MaxMemoryBytes(&self) -> u64 { self.max_memory_mb * 1024 * 1024 }

	/// Convert initial memory to bytes
	pub fn InitialMemoryBytes(&self) -> u64 {
		self.initial_memory_mb * 1024 * 1024
	}

	/// Reject a limit set that cannot be honoured as configured.
	///
	/// The only internal contradiction a caller can express here is an
	/// initial allocation larger than the ceiling it is drawn from; refusing
	/// it at construction keeps the policy honest instead of clamping it
	/// silently.
	///
	/// # Errors
	///
	/// Returns an error when `initial_memory_mb` exceeds `max_memory_mb`.
	pub fn validate(&self) -> Result<()> {
		if self.initial_memory_mb > self.max_memory_mb {
			return Err(anyhow::anyhow!(
				"initial_memory_mb ({}) exceeds max_memory_mb ({})",
				self.initial_memory_mb,
				self.max_memory_mb
			));
		}

		Ok(())
	}

	/// Validate memory request
	///
	/// # Errors
	///
	/// Returns an error when the usage plus request overflows `u64` or exceeds
	/// `MaxMemoryBytes`.
	pub fn ValidateRequest(
		&self,

		requested_bytes:u64,

		current_usage:u64,
	) -> Result<()> {
		// Usage and request are both caller-supplied, so their sum can
		// overflow. An overflowed sum would wrap to a small number and pass
		// the ceiling check below, so refuse it instead.
		let total = G!(Take_Some_Or(
			current_usage.checked_add(requested_bytes),
			total,
			{
				return Err(anyhow::anyhow!(
					"Memory request overflows: {} + {} bytes",
					current_usage,
					requested_bytes
				));
			}
		));

		if total > self.MaxMemoryBytes() {
			return Err(anyhow::anyhow!(
				"Memory request exceeds limit: {} + {} > {} bytes",
				current_usage,
				requested_bytes,
				self.MaxMemoryBytes()
			));
		}

		Ok(())
	}
}

/// Memory allocation record for tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryAllocation {
	/// Unique allocation identifier
	pub id:String,

	/// Instance ID that owns this memory
	pub instance_id:String,

	/// Memory type/identifier
	pub memory_type:String,

	/// Amount of memory allocated in bytes
	pub size_bytes:u64,

	/// Maximum size this allocation can grow to
	pub max_size_bytes:u64,

	/// Allocation timestamp
	pub allocated_at:u64,

	/// Whether this memory is shared
	pub is_shared:bool,
}

/// Memory statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryStats {
	/// Total memory allocated in bytes
	pub total_allocated:u64,

	/// Total memory allocated in MB
	pub total_allocated_mb:f64,

	/// Number of memory allocations
	pub allocation_count:usize,

	/// Number of memory deallocations
	pub deallocation_count:usize,

	/// Peak memory usage in bytes
	pub peak_memory_bytes:u64,

	/// Peak memory usage in MB
	pub peak_memory_mb:f64,
}

impl Default for MemoryStats {
	fn default() -> Self {
		Self {
			allocation_count:0,

			deallocation_count:0,

			peak_memory_bytes:0,

			peak_memory_mb:0.0,

			total_allocated:0,

			total_allocated_mb:0.0,
		}
	}
}

impl MemoryStats {
	/// Update stats with new allocation
	pub fn RecordAllocation(&mut self, size_bytes:u64) {
		self.total_allocated += size_bytes;

		self.allocation_count += 1;

		if self.total_allocated > self.peak_memory_bytes {
			self.peak_memory_bytes = self.total_allocated;
		}

		self.total_allocated_mb =
			self.total_allocated as f64 / (1024.0 * 1024.0);

		self.peak_memory_mb = self.peak_memory_bytes as f64 / (1024.0 * 1024.0);
	}

	/// Update stats with deallocation
	pub fn RecordDeallocation(&mut self, size_bytes:u64) {
		self.total_allocated = self.total_allocated.saturating_sub(size_bytes);

		self.deallocation_count += 1;

		self.total_allocated_mb =
			self.total_allocated as f64 / (1024.0 * 1024.0);
	}

	/// Update stats with growth of an existing allocation.
	pub fn RecordGrowth(&mut self, size_bytes:u64) {
		self.total_allocated = self.total_allocated.saturating_add(size_bytes);

		if self.total_allocated > self.peak_memory_bytes {
			self.peak_memory_bytes = self.total_allocated;
		}

		self.total_allocated_mb =
			self.total_allocated as f64 / (1024.0 * 1024.0);

		self.peak_memory_mb = self.peak_memory_bytes as f64 / (1024.0 * 1024.0);
	}
}

/// WASM Memory Manager
#[derive(Debug)]
pub struct MemoryManagerImpl {
	/// Configured limits for this manager.
	limits:MemoryLimits,

	/// Active allocation records.
	allocations:Vec<MemoryAllocation>,

	/// Running allocation statistics.
	stats:Arc<MemoryStats>,

	/// Peak tracked usage in bytes.
	peak_usage:Arc<AtomicU64>,
}

impl MemoryManagerImpl {
	/// Create a new memory manager with the given limits
	pub fn new(limits:MemoryLimits) -> Self {
		Self {
			allocations:Vec::new(),

			limits,

			peak_usage:Arc::new(AtomicU64::new(0)),

			stats:Arc::new(MemoryStats::default()),
		}
	}

	/// Get the current memory limits
	pub fn limits(&self) -> &MemoryLimits { &self.limits }

	/// Get current memory statistics
	pub fn stats(&self) -> &MemoryStats { &self.stats }

	/// Get peak memory usage
	pub fn PeakUsageBytes(&self) -> u64 {
		self.peak_usage.load(Ordering::Relaxed)
	}

	/// Get peak memory usage in MB
	pub fn PeakUsageMB(&self) -> f64 {
		self.peak_usage.load(Ordering::Relaxed) as f64 / (1024.0 * 1024.0)
	}

	/// Get current memory usage in bytes
	pub fn CurrentUsageBytes(&self) -> u64 {
		self.allocations.iter().map(|a| a.size_bytes).sum()
	}

	/// Get current memory usage in MB
	pub fn CurrentUsageMB(&self) -> f64 {
		self.CurrentUsageBytes() as f64 / (1024.0 * 1024.0)
	}

	/// Check if memory can be allocated
	pub fn CanAllocate(&self, requested_bytes:u64) -> bool {
		let current = self.CurrentUsageBytes();

		// Same overflow hazard as `ValidateRequest`: a wrapped sum would
		// answer "yes" to a request the ceiling cannot hold.
		match current.checked_add(requested_bytes) {
			Some(total) => total <= self.limits.MaxMemoryBytes(),

			None => false,
		}
	}

	/// Book the configured initial allocation for an instance.
	///
	/// `initial_memory_mb` is the memory the sandbox grants an instance at
	/// start-up. Wasmtime takes a guest's initial linear-memory size from the
	/// module's `MemoryType`, so the host cannot impose it on a guest-declared
	/// memory; what the host can do is record the grant as the instance's
	/// opening allocation, which is what this does. The reservation is
	/// per-instance and is not run through [`Self::ValidateRequest`]: the
	/// ceiling applies to the instance's own growth, not to the configured
	/// grant repeated across instances.
	///
	/// Returns the number of bytes reserved (0 when the configured initial
	/// allocation is 0).
	pub fn ReserveInitialMemory(&mut self, instance_id:&str) -> u64 {
		let bytes = self.limits.InitialMemoryBytes();

		if bytes == 0 {
			return 0;
		}

		let allocation = MemoryAllocation {
			allocated_at:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),

			id:format!("initial-{}", uuid::Uuid::new_v4()),

			instance_id:instance_id.to_string(),

			is_shared:false,

			max_size_bytes:self.limits.MaxMemoryBytes().saturating_sub(bytes),

			memory_type:"initial".to_string(),

			size_bytes:bytes,
		};

		self.allocations.push(allocation);

		Arc::make_mut(&mut self.stats).RecordAllocation(bytes);

		let new_peak = self.CurrentUsageBytes();

		if new_peak > self.peak_usage.load(Ordering::Relaxed) {
			self.peak_usage.store(new_peak, Ordering::Relaxed);
		}

		dev_log!(
			"wasm",
			"Reserved configured initial allocation of {} bytes for instance \
			 {}",
			bytes,
			instance_id
		);

		bytes
	}

	/// Allocate memory for a WASM instance
	///
	/// # Errors
	///
	/// Returns an error when `ValidateRequest` fails or the allocation count
	/// has reached `max_memories`.
	pub fn AllocateMemory(
		&mut self,

		instance_id:&str,

		memory_type:&str,

		requested_bytes:u64,
	) -> Result<u64> {
		dev_log!(
			"wasm",
			"Allocating {} bytes for instance {} (type: {})",
			requested_bytes,
			instance_id,
			memory_type
		);

		let current_usage = self.CurrentUsageBytes();

		// Validate against limits
		self.limits
			.ValidateRequest(requested_bytes, current_usage)
			.context("Memory allocation validation failed")?;

		// Check allocation count limit
		if self.allocations.len() >= self.limits.max_memories {
			return Err(anyhow::anyhow!(
				"Maximum number of memory allocations reached: {}",
				self.limits.max_memories
			));
		}

		// Create allocation record
		let allocation = MemoryAllocation {
			allocated_at:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)?
				.as_secs(),

			id:format!("alloc-{}", uuid::Uuid::new_v4()),

			instance_id:instance_id.to_string(),

			is_shared:false,

			// `ValidateRequest` guarantees the sum fits, but `current_usage`
			// can already exceed the ceiling through the configured initial
			// reservation, so saturate rather than underflow.
			max_size_bytes:self
				.limits
				.MaxMemoryBytes()
				.saturating_sub(current_usage),

			memory_type:memory_type.to_string(),

			size_bytes:requested_bytes,
		};

		self.allocations.push(allocation);

		// Update stats
		Arc::make_mut(&mut self.stats).RecordAllocation(requested_bytes);

		// Update peak usage
		let new_peak = self.CurrentUsageBytes();

		if new_peak > self.peak_usage.load(Ordering::Relaxed) {
			self.peak_usage.store(new_peak, Ordering::Relaxed);
		}

		dev_log!(
			"wasm",
			"Memory allocated successfully. Total usage: {} MB",
			self.CurrentUsageMB()
		);

		Ok(requested_bytes)
	}

	/// Deallocate memory for a WASM instance
	pub fn DeallocateMemory(
		&mut self,

		instance_id:&str,

		memory_id:&str,
	) -> Result<bool> {
		dev_log!(
			"wasm",
			"Deallocating memory {} for instance {}",
			memory_id,
			instance_id
		);

		let pos = self
			.allocations
			.iter()
			.position(|a| a.instance_id == instance_id && a.id == memory_id);

		match pos {
			Some(pos) => {
				let allocation = self.allocations.remove(pos);

				// Update stats
				Arc::make_mut(&mut self.stats)
					.RecordDeallocation(allocation.size_bytes);

				dev_log!(
					"wasm",
					"Memory deallocated successfully. Remaining usage: {} MB",
					self.CurrentUsageMB()
				);

				Ok(true)
			},

			None => {
				dev_log!(
					"wasm",
					"warn: memory allocation not found: {} for instance {}",
					memory_id,
					instance_id
				);

				Ok(false)
			},
		}
	}

	/// Deallocate all memory for an instance
	pub fn DeallocateAllForInstance(&mut self, instance_id:&str) -> usize {
		dev_log!(
			"wasm",
			"Deallocating all memory for instance {}",
			instance_id
		);

		let initial_count = self.allocations.len();

		let FreedBytes:u64 = self
			.allocations
			.iter()
			.filter(|a| a.instance_id == instance_id)
			.map(|a| a.size_bytes)
			.sum();

		self.allocations.retain(|a| a.instance_id != instance_id);

		let deallocated_count = initial_count - self.allocations.len();

		if deallocated_count > 0 {
			Arc::make_mut(&mut self.stats).RecordDeallocation(FreedBytes);

			dev_log!(
				"wasm",
				"Deallocated {} memory allocations for instance {}",
				deallocated_count,
				instance_id
			);
		}

		deallocated_count
	}

	/// Grow existing memory allocation
	///
	/// # Errors
	///
	/// Returns an error when the allocation is not found or `ValidateRequest`
	/// fails for the additional bytes.
	pub fn GrowMemory(
		&mut self,

		instance_id:&str,

		memory_id:&str,

		additional_bytes:u64,
	) -> Result<u64> {
		dev_log!(
			"wasm",
			"Growing memory {} for instance {} by {} bytes",
			memory_id,
			instance_id,
			additional_bytes
		);

		// Calculate current usage before mutable borrow
		let current_usage = self.CurrentUsageBytes();

		let allocation = self
			.allocations
			.iter_mut()
			.find(|a| a.instance_id == instance_id && a.id == memory_id)
			.ok_or_else(|| anyhow::anyhow!("Memory allocation not found"))?;

		// Validate against limits
		self.limits
			.ValidateRequest(additional_bytes, current_usage)
			.context("Memory growth validation failed")?;

		allocation.size_bytes =
			allocation.size_bytes.saturating_add(additional_bytes);

		let NewSize = allocation.size_bytes;

		Arc::make_mut(&mut self.stats).RecordGrowth(additional_bytes);

		let new_peak = self.CurrentUsageBytes();

		if new_peak > self.peak_usage.load(Ordering::Relaxed) {
			self.peak_usage.store(new_peak, Ordering::Relaxed);
		}

		dev_log!(
			"wasm",
			"Memory grown successfully. New size: {} bytes",
			NewSize
		);

		Ok(NewSize)
	}

	/// Get all allocations for an instance
	pub fn GetAllocationsForInstance(
		&self,

		instance_id:&str,
	) -> Vec<&MemoryAllocation> {
		self.allocations
			.iter()
			.filter(|a| a.instance_id == instance_id)
			.collect()
	}

	/// Check if memory limits are exceeded
	pub fn IsExceeded(&self) -> bool {
		self.CurrentUsageBytes() > self.limits.MaxMemoryBytes()
	}

	/// Get memory usage percentage
	pub fn UsagePercentage(&self) -> f64 {
		(self.CurrentUsageBytes() as f64 / self.limits.MaxMemoryBytes() as f64)
			* 100.0
	}

	/// Reset all allocations and stats (use with caution)
	pub fn reset(&mut self) {
		self.allocations.clear();

		self.stats = Arc::new(MemoryStats::default());

		self.peak_usage.store(0, Ordering::Relaxed);

		dev_log!("wasm", "Memory manager reset");
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	/// Asserts the default limits use a 512 MB ceiling and 64 MB initial
	/// grant.
	#[test]
	fn test_memory_limits_default() {
		let limits = MemoryLimits::default();

		assert_eq!(limits.max_memory_mb, 512);

		assert_eq!(limits.initial_memory_mb, 64);
	}

	/// Asserts `new` stores the three supplied limits.
	#[test]
	fn test_memory_limits_custom() {
		let limits = MemoryLimits::new(1024, 128, 50);

		assert_eq!(limits.max_memory_mb, 1024);

		assert_eq!(limits.initial_memory_mb, 128);

		assert_eq!(limits.max_instances, 50);
	}

	/// Asserts `ValidateRequest` accepts requests up to the byte ceiling and
	/// refuses one byte beyond it.
	#[test]
	fn test_memory_limits_validation() {
		// `ValidateRequest` takes BYTES, not MB: a 100 MB cap is 104_857_600
		// bytes, so a 150-byte request is far inside the bound.
		let limits = MemoryLimits::new(100, 10, 10);

		let max = limits.MaxMemoryBytes();

		// Valid request
		assert!(limits.ValidateRequest(50, 0).is_ok());

		// Exactly at the cap is still valid (the check is strictly
		// greater-than)
		assert!(limits.ValidateRequest(max, 0).is_ok());

		// Exceeds limit
		assert!(limits.ValidateRequest(max + 1, 0).is_err());

		// Usage plus request exceeds the cap
		assert!(
			limits.ValidateRequest(50 * 1024 * 1024, 60 * 1024 * 1024).is_err()
		);
	}

	/// Asserts a new manager starts with zero usage and no allocations.
	#[test]
	fn test_memory_manager_creation() {
		let manager = MemoryManagerImpl::new(MemoryLimits::default());

		assert_eq!(manager.CurrentUsageBytes(), 0);

		assert_eq!(manager.allocations.len(), 0);
	}

	/// Asserts one allocation records its size as current usage.
	#[test]
	fn test_memory_allocation() {
		let mut manager = MemoryManagerImpl::new(MemoryLimits::default());

		assert!(manager.AllocateMemory("test-instance", "heap", 1024).is_ok());

		assert_eq!(manager.CurrentUsageBytes(), 1024);

		assert_eq!(manager.allocations.len(), 1);
	}

	/// Asserts deallocating a known allocation clears it and its usage.
	#[test]
	fn test_memory_deallocation() {
		let mut manager = MemoryManagerImpl::new(MemoryLimits::default());

		manager.AllocateMemory("test-instance", "heap", 1024).unwrap();

		let allocation = &manager.allocations[0];

		assert!(
			manager
				.DeallocateMemory("test-instance", &allocation.id.clone())
				.is_ok()
		);

		assert_eq!(manager.CurrentUsageBytes(), 0);

		assert_eq!(manager.allocations.len(), 0);
	}

	/// Asserts `MemoryStats` counts an allocation and a deallocation.
	#[test]
	fn test_memory_stats() {
		let mut stats = MemoryStats::default();

		stats.RecordAllocation(1024);

		assert_eq!(stats.allocation_count, 1);

		assert_eq!(stats.total_allocated, 1024);

		stats.RecordDeallocation(512);

		assert_eq!(stats.deallocation_count, 1);

		assert_eq!(stats.total_allocated, 512);
	}

	/// Asserts 500 MB of a 1000 MB cap reports 50 percent usage.
	#[test]
	fn test_memory_usage_percentage() {
		// The manager tracks BYTES: 500 MB of a 1000 MB cap is 50%.
		let limits = MemoryLimits::new(1000, 0, 0);

		let mut manager = MemoryManagerImpl::new(limits);

		manager.AllocateMemory("test", "heap", 500 * 1024 * 1024).unwrap();

		assert_eq!(manager.UsagePercentage(), 50.0);
	}

	/// Asserts `ValidateRequest` refuses a sum that overflows `u64`.
	#[test]
	fn test_validate_request_refuses_overflow() {
		// `current_usage + requested_bytes` must not wrap: u64::MAX + 1
		// wrapped to 0 would have passed the ceiling check.
		let limits = MemoryLimits::default();

		assert!(limits.ValidateRequest(1, u64::MAX).is_err());

		assert!(limits.ValidateRequest(u64::MAX, u64::MAX).is_err());
	}

	/// Asserts `CanAllocate` returns `false` for a request that overflows.
	#[test]
	fn test_can_allocate_refuses_overflow() {
		assert!(
			!MemoryManagerImpl::new(MemoryLimits::default())
				.CanAllocate(u64::MAX)
		);
	}

	/// Asserts `validate` refuses an initial grant above the ceiling.
	#[test]
	fn test_limits_reject_initial_above_max() {
		// A 10 MB initial grant drawn from a 1 MB ceiling is a contradiction
		// the sandbox cannot honour, so it is refused rather than clamped.
		let limits = MemoryLimits::new(1, 10, 10);

		assert!(limits.validate().is_err());

		assert!(MemoryLimits::new(10, 10, 10).validate().is_ok());
	}

	/// Asserts `ReserveInitialMemory` books the configured grant as an
	/// allocation.
	#[test]
	fn test_initial_allocation_is_reserved() {
		// `initial_memory_mb` is applied: registering an instance books the
		// configured grant as its opening allocation.
		let limits = MemoryLimits::new(100, 8, 10);

		let initial = limits.InitialMemoryBytes();

		let mut manager = MemoryManagerImpl::new(limits);

		assert_eq!(manager.ReserveInitialMemory("inst-a"), initial);

		assert_eq!(manager.CurrentUsageBytes(), initial);

		let allocations = manager.GetAllocationsForInstance("inst-a");

		assert_eq!(allocations.len(), 1);

		assert_eq!(allocations[0].size_bytes, initial);
	}

	/// Asserts the exact ceiling is accepted and one byte more leaves the
	/// manager unchanged.
	#[test]
	fn test_memory_allocation_boundary() {
		// A 1 MB cap: the exact cap is accepted, one byte more is refused and
		// leaves the manager unchanged.
		let limits = MemoryLimits::new(1, 0, 10);

		let max = limits.MaxMemoryBytes();

		let mut manager = MemoryManagerImpl::new(limits);

		assert!(manager.AllocateMemory("inst", "heap", max).is_ok());

		assert_eq!(manager.CurrentUsageBytes(), max);

		assert!(manager.AllocateMemory("inst", "heap", 1).is_err());

		assert_eq!(manager.CurrentUsageBytes(), max);

		assert_eq!(manager.allocations.len(), 1);
	}
}

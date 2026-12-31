//! # WASM::Engine::MemoryManager::Test: memory manager tests
//!
//! ## Contract
//!
//! - Covers default/custom limits, validation, manager creation, allocation,
//!   deallocation, stats, usage percentage, overflow refusal and boundary
//!   cases.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here allocates real Wasmtime linear memory.

#[cfg(test)]
mod Test {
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

	use crate::WASM::Engine::MemoryManager::{
		Contract::{
			MemoryLimits::ContractMemoryLimits as MemoryLimits,
			MemoryStats::ContractMemoryStats as MemoryStats,
		},
		EngineMemoryManager as MemoryManagerImpl,
	};
}

//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Subscription: event subscriptions
//!
//! ## Contract
//!
//! - Declares `GetEventSubscriptions`, `IsEventMethod`, `IsProviderRegistration`,
//!   `RecordProviderRegistration`, `RecordSubscription`,
//!   `RemoveProviderRegistration`, `RemoveSubscription` and
//!   `SetEventDispatcher`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod GetEventSubscriptions;

pub mod IsEventMethod;

pub mod IsProviderRegistration;

pub mod RecordProviderRegistration;

pub mod RecordSubscription;

pub mod RemoveProviderRegistration;

pub mod RemoveSubscription;

pub mod SetEventDispatcher;

//! # API::VSCode::Contract: disposable handles, registrations and selectors
//!
//! ## Contract
//!
//! - Declares the contract children: `Disposable`, `Registration`,
//!   `ProviderStore`, `DocumentFilter` and `DocumentSelector`.
//! - `MUST NOT` define a facade type in this file; each child owns its
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract and
//!   refusals.

pub mod Disposable;

pub mod DocumentFilter;

pub mod DocumentSelector;

pub mod ProviderStore;

pub mod Registration;

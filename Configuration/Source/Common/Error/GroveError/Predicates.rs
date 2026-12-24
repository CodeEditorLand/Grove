//! # Common::Error::GroveError::Predicates: error classification
//!
//! ## Contract
//!
//! - `IsRecoverable`: true for `Timeout`, `TransportError`, `ConnectionError`
//!   and `ResourceExhausted`.
//! - `IsTransient`: true for `Timeout`, `TransportError` and
//!   `ConnectionError`.
//!
//! ## Limits
//!
//! - Predicates only classify; they do not retry or recover.

pub mod IsRecoverable;

pub mod IsTransient;

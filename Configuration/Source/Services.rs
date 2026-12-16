//! # Services: the services Grove runs
//!
//! ## What this is
//!
//! Schema index: the service configuration, the service trait and the
//! configuration service each live in their own file beside this one.
//!
//! ## What it refuses
//!
//! - A definition at the index: every item has its own address, so this file
//!   cannot become a second home for any of them.

pub mod ConfigurationService;

pub mod Service;

pub mod ServiceConfig;

#[cfg(test)]
mod Tests;

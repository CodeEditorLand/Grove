//! # Services: the services Grove runs
//!
//! ## Contract
//!
//! - Schema index: declares `ConfigurationService`, `Service`, `ServiceConfig`
//!   and the test module; holds no definition of its own.
//! - `MUST NOT` hold a definition at the index: each child has its own file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own the service
//!   trait and configuration service.

pub mod ConfigurationService;

pub mod Service;

pub mod ServiceConfig;

#[cfg(test)]
mod Test;

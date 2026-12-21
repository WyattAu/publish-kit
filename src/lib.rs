//! # publish-kit
//!
//! The estate's release orchestration, extracted from the manual process
//! that shipped executor-kit v0.1..v0.3:
//!
//! - **dependency order**: a workspace's publishable crates in the order
//!   crates.io will accept them (dependencies first), from `cargo metadata`.
//! - **preflight**: the checks that caught real failures (version list,
//!   tag agreement, clean tree) before anything irreversible happens.
//! - **rate-limit choreography**: crates.io's new-crate limit tells you
//!   when to retry; the kit parses that and waits instead of failing.
//! - **index wait**: a crate is not usable by consumers until the index
//!   serves it, so publishing the next dependent waits for it.
//!
//! Everything is dry-run by default; `--execute` is the only way to
//! publish, and every step is re-runnable.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod order;
pub mod preflight;
pub mod ratelimit;

pub use order::{publish_order, PublishPlan};
pub use preflight::{preflight, Check};
pub use ratelimit::retry_after;

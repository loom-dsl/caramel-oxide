// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The trial of `ows-rs` (tpm ep003-ows-rs-trial): a runner that embeds it
//! unchanged and runs workflow documents on one host.
//!
//! Nothing here belongs to caramel-oxide's engine, and the engine uses nothing
//! from here.

pub mod agent;
pub mod replies;
pub mod runner;
pub mod secrets;
pub mod service;
pub mod store;

pub use agent::Agent;
pub use replies::{Replies, Reply};
pub use runner::{Document, Run, Runner, Settings};
pub use secrets::SecretFiles;
pub use service::Service;

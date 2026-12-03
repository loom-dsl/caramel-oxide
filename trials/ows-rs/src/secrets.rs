// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Secrets a document names and the runner reads from files
//! (st011-an-agents-lifecycle R1.1).

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ows_core::SecretResolver;

/// Reads each secret from its file when a run starts or is resumed.
///
/// `ows-rs` asks once for each run. Kubernetes replaces a service account's
/// token while the pod runs, so a run that is longer than the token's life goes
/// on with the one it started with.
#[derive(Default)]
pub struct SecretFiles(pub HashMap<String, PathBuf>);

impl SecretResolver for SecretFiles {
    fn resolve(&self, name: &str) -> Option<String> {
        let file = self.0.get(name)?;
        match fs::read_to_string(file) {
            Ok(secret) => Some(secret.trim_end().to_string()),
            Err(error) => {
                tracing::warn!(name, file = %file.display(), %error, "a secret is not read");
                None
            }
        }
    }
}

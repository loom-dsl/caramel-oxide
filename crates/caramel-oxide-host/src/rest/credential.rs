// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The credential of a request: one header on its way out, and `[redacted]` on
//! its way back (srd024-the-tool-kinds R5.5).

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;

use caramel_oxide::engine::rest::RestEnd;
use reqwest::header::HeaderValue;
use thiserror::Error;

const SCHEME: &[u8] = b"Bearer ";
const REDACTED: &[u8] = b"[redacted]";

/// No header can hold the credential.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the credential has a character that no header can hold")]
pub(super) struct NoHeader;

/// The value of a credential. It has no `Debug`, so that no message can show it.
pub(super) struct Credential<'a>(&'a [u8]);

impl<'a> Credential<'a> {
    /// Reads the variable that holds it, or returns `None` when that is empty or
    /// missing.
    pub fn read(environment: &'a BTreeMap<OsString, OsString>, variable: &str) -> Option<Self> {
        let value = environment.get(OsStr::new(variable))?.as_bytes();
        (!value.is_empty()).then_some(Self(value))
    }

    /// Returns the value of the header `Authorization`.
    ///
    /// # Errors
    ///
    /// Returns an error when no header can hold the credential, such as one with
    /// a line break. It does not show the credential.
    pub fn bearer(&self) -> Result<HeaderValue, NoHeader> {
        let value = HeaderValue::from_bytes(&[SCHEME, self.0].concat());
        let mut value = value.map_err(|_| NoHeader)?;
        value.set_sensitive(true);
        Ok(value)
    }

    /// Takes the credential out of everything a server sent.
    pub fn redacted(&self, mut end: RestEnd) -> RestEnd {
        match &mut end {
            RestEnd::Answered(answer) => {
                self.redact(&mut answer.body);
                for (_, value) in &mut answer.headers {
                    self.redact(value);
                }
            }
            RestEnd::Denied { url: text, .. }
            | RestEnd::NoAnswer { reason: text }
            | RestEnd::BrokenAnswer { reason: text } => {
                let mut bytes = std::mem::take(text).into_bytes();
                self.redact(&mut bytes);
                *text = String::from_utf8_lossy(&bytes).into_owned();
            }
            RestEnd::NoCredential | RestEnd::TooLong => {}
        }
        end
    }

    fn redact(&self, bytes: &mut Vec<u8>) {
        // A server gets a header's value without the blanks around it.
        let value = self.0.trim_ascii();
        if value.is_empty() {
            return;
        }
        let mut kept = 0;
        while let Some(found) = bytes[kept..]
            .windows(value.len())
            .position(|at| at == value)
        {
            let start = kept + found;
            bytes.splice(start..start + value.len(), REDACTED.iter().copied());
            kept = start + REDACTED.len();
        }
    }
}

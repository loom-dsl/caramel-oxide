// Copyright (C) 2026 Petar Djukic
// SPDX-License-Identifier: GPL-3.0-only
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3 of the License.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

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
        let mut kept = Vec::with_capacity(bytes.len());
        let mut rest = &bytes[..];
        while let [first, after @ ..] = rest {
            if let Some(after) = without(value, rest) {
                kept.extend_from_slice(REDACTED);
                rest = after;
                continue;
            }
            kept.push(*first);
            rest = after;
            // The second character of an escape begins no other one.
            if let (b'\\', [second, after @ ..]) = (first, rest)
                && !rest.starts_with(value)
            {
                kept.push(*second);
                rest = after;
            }
        }
        *bytes = kept;
    }
}

/// Returns what follows the credential `value` at the start of `text`, where it
/// stands as it is or with some of its characters as JSON escapes them.
fn without<'a>(value: &[u8], text: &'a [u8]) -> Option<&'a [u8]> {
    text.strip_prefix(value).or_else(|| {
        let mut characters = str::from_utf8(value).ok()?.chars();
        characters.try_fold(text, |text, character| after(character, text))
    })
}

/// Returns what follows one character at the start of a JSON text.
fn after(character: char, text: &[u8]) -> Option<&[u8]> {
    let Some(escaped) = text.strip_prefix(b"\\") else {
        return text.strip_prefix(character.encode_utf8(&mut [0; 4]).as_bytes());
    };
    if let ('"' | '\\' | '/', Some((&second, rest))) = (character, escaped.split_first())
        && char::from(second) == character
    {
        return Some(rest);
    }
    let mut units = [0; 2];
    let mut units = character.encode_utf16(&mut units).iter();
    units.try_fold(text, |text, unit| {
        let (digits, rest) = text.strip_prefix(b"\\u")?.split_at_checked(4)?;
        let is_unit = digits.eq_ignore_ascii_case(format!("{unit:04x}").as_bytes());
        is_unit.then_some(rest)
    })
}

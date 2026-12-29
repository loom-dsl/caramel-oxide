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

//! The value of a flag, as both engines read it.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;

/// The directory that a word is over.
pub const DIRECTORY: &str = "--directory";

/// What an engine runs.
pub const PROFILE: &str = "--profile";

/// The flags of either engine that do not take the next argument as their value.
/// Every other one does, whatever that argument looks like.
const ALONE: [&str; 5] = [
    "--dump-config",
    "--help",
    "--validate-config",
    "--verbose-trace",
    "--version",
];

/// What ends the flags.
const END: &str = "--";

/// Returns the value of `flag` among `arguments`, after a space or after `=`. The
/// last of two counts, and an empty one is none. An engine refuses what is no flag
/// of it, so a wrong argument needs no care here.
///
/// agent-kernel v0.20261203.0 read `--core-root --directory a` as one flag, and
/// `--directory a --directory=` and `-- --directory a` as none.
pub fn value<'a>(arguments: &'a [OsString], flag: &str) -> Option<&'a OsStr> {
    let mut found = None;
    let mut arguments = arguments.iter().map(OsString::as_os_str);
    while let Some(argument) = arguments.next().filter(|argument| *argument != END) {
        let is_flag = argument.as_bytes().starts_with(END.as_bytes());
        if !is_flag || ALONE.iter().any(|alone| argument == *alone) {
            continue;
        }
        let mut parts = argument.as_bytes().splitn(2, |byte| *byte == b'=');
        let name = parts.next();
        let value = parts.next().map(OsStr::from_bytes);
        let value = value.or_else(|| arguments.next());
        if name == Some(flag.as_bytes()) {
            found = value;
        }
    }
    found.filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_is_read_as_the_engines_read_it() {
        for (arguments, want) in [
            ("", None),
            ("--directory a", Some("a")),
            ("--directory=a", Some("a")),
            ("--directory a=b", Some("a=b")),
            ("--directory=a=b", Some("a=b")),
            ("--directory a --directory=b", Some("b")),
            ("--directory=a --directory b", Some("b")),
            ("--directory a --directory=", None),
            ("--directory", None),
            ("--directory --version", Some("--version")),
            ("--core-root --directory a", None),
            ("--core-root=x --directory a", Some("a")),
            ("--version --directory a", Some("a")),
            ("--validate-config --directory a", Some("a")),
            ("--validate-config=false --directory a", Some("a")),
            ("-v --directory a", Some("a")),
            ("word - --directory a", Some("a")),
            ("-- --directory a", None),
            ("--directory a -- --directory b", Some("a")),
            ("--directory-of a", None),
        ] {
            let arguments: Vec<OsString> = arguments.split(' ').map(OsString::from).collect();
            let got = value(&arguments, DIRECTORY);
            assert_eq!(got, want.map(OsStr::new), "{arguments:?}");
        }
        let empty = ["--directory", "a", "--directory", ""].map(OsString::from);
        assert_eq!(value(&empty, DIRECTORY), None);
    }
}

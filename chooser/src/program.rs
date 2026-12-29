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

//! The program itself, told from an engine that has its name.

use std::fs;
use std::io;
use std::path::Path;

/// What a choosing program begins each of its lines with: this one, and the
/// canary's that came before it (ARCHITECTURE decision 17). Each is in two parts
/// here, because a program that looks for the words must not hold them: xtask has
/// this library and the name `agent-kernel` where it wraps an engine.
const SAYS: [[&str; 2]; 2] = [
    ["the choosing program of", "caramel-oxide"],
    ["the canary of", "caramel-oxide"],
];

/// Whether `file` is a choosing program of caramel-oxide, of this build or of
/// another one, or the canary's program before it. install.sh tells it by the same
/// words.
///
/// The words that it says are in its file, and in no engine's. Nothing is started,
/// since the program would start an engine, whatever it was asked. And no list of
/// what was put in place is needed, which could be lost while the program is there.
///
/// # Errors
///
/// Returns an error when the file cannot be read.
pub fn is_program(file: &Path) -> io::Result<bool> {
    let text = fs::read(file)?;
    Ok(SAYS
        .iter()
        .any(|words| holds(&text, words.join(" ").as_bytes())))
}

/// Whether `text` holds `words`. An engine has up to 80 MB, so it looks at about one
/// byte for each length of the words (Horspool).
fn holds(text: &[u8], words: &[u8]) -> bool {
    let Some((_, before)) = words.split_last() else {
        return true;
    };
    let mut from = 0;
    while let Some(here) = text.get(from..from + words.len()) {
        if here == words {
            return true;
        }
        // The next place where the words could have this last byte.
        let last = here[before.len()];
        let back = before.iter().rev().position(|byte| *byte == last);
        from += back.map_or(words.len(), |back| back + 1);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_are_found_wherever_they_stand() {
        for (text, words, want) in [
            ("", "abcab", false),
            ("abcab", "abcab", true),
            ("abca", "abcab", false),
            ("xxabcab", "abcab", true),
            ("abcabcab", "cabc", true),
            ("ababababc", "ababc", true),
            ("aaaaab", "aab", true),
            ("aaaaaa", "aab", false),
            ("abcaxabcabx", "abcab", true),
            ("x", "x", true),
            ("ab", "c", false),
        ] {
            let got = holds(text.as_bytes(), words.as_bytes());
            assert_eq!(got, want, "{words} in {text}");
        }
    }

    #[test]
    fn this_program_and_the_canarys_are_known() {
        let dir = tempfile::tempdir().expect("a directory");
        let file = dir.path().join("program");
        for (text, want) in [
            (SAYS[0].join(" "), true),
            (format!("#!/bin/sh\n# {}\n", SAYS[1].join(" ")), true),
            ("caramel-oxide version 1".to_owned(), false),
            (SAYS[0].concat(), false),
        ] {
            fs::write(&file, &text).expect("write a file");
            assert_eq!(is_program(&file).expect("it reads"), want, "{text}");
        }
    }
}

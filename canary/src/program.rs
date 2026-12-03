// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The program itself, told from an engine that has its name.

use std::fs;
use std::io;
use std::path::Path;

/// What the program begins each of its lines with. It is in two parts here, because
/// a program that looks for the words must not hold them.
const SAYS: [&str; 2] = ["the canary of", "caramel-oxide"];

/// Whether `file` is the canary's program, of this build or of another one.
///
/// The words that it says are in its file, and in no engine's. Nothing is started,
/// since the program would start an engine, whatever it was asked. And no list of
/// what was put in place is needed, which could be lost while the program is there.
///
/// # Errors
///
/// Returns an error when the file cannot be read.
pub fn is_program(file: &Path) -> io::Result<bool> {
    Ok(holds(&fs::read(file)?, SAYS.join(" ").as_bytes()))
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
}

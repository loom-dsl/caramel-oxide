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

//! Texts by their lines: numbered, as `file_read` shows a file, and cut after so
//! many (srd024-the-tool-kinds R7.3, R10.4, R10.6, R10.7).
//!
//! A text is split at each newline, so one that ends with a newline has one empty
//! line more. Nothing else ends a line.

use std::io::Write as _;

use crate::model::{Located, Value};

use super::json;

/// Returns the lines of `text` from `first` to `last`, each as `<number>|<line>`.
/// Both are in the range, which begins at 1, and a `last` after the last line is
/// that line. The numbers have spaces before them up to the width of the last one.
pub(super) fn numbered(text: &[u8], first: usize, last: usize) -> Vec<u8> {
    let last = last.min(count(text));
    let width = last.to_string().len();
    let mut out = Vec::new();
    for (number, line) in (1..=last).zip(split(text)).skip(first.saturating_sub(1)) {
        if number > first {
            out.push(b'\n');
        }
        // Writing to a vector cannot fail.
        let _ = write!(out, "{number:width$}|");
        out.extend_from_slice(line);
    }
    out
}

/// Returns the most lines that an `output_cap` allows, which has no limit unless
/// it is above 0, or the cap itself when it is no number or [`too_large`]. A
/// fraction is cut off.
pub(super) fn most(cap: Option<&Located<Value>>) -> Result<Option<usize>, &Located<Value>> {
    let Some(declared) = cap else {
        return Ok(None);
    };
    match json::declared(&declared.value) {
        json::Value::Null => Ok(None),
        json::Value::Number(most) if !too_large(&most) => Ok(above_zero(&most)),
        _ => Err(declared),
    }
}

/// Returns whether a number is above the largest whole one of 64 bits with a sign.
fn too_large(number: &serde_json::Number) -> bool {
    // As a float, the largest one is this, the one after it.
    const LARGEST: f64 = 9_223_372_036_854_775_808.0;
    number.as_u64().map_or_else(
        || json::float(number) > LARGEST,
        |whole| i64::try_from(whole).is_err(),
    )
}

/// Returns a number without its fraction, or `None` when that is not above 0.
/// One that is too large is the largest one.
pub(super) fn above_zero(number: &serde_json::Number) -> Option<usize> {
    let number = json::whole(json::float(number));
    (number > 0).then(|| usize::try_from(number).unwrap_or(usize::MAX))
}

/// Returns the first `most` lines of `text` and how many are left out, or the
/// text itself when it has no more.
pub(super) fn cut(mut text: Vec<u8>, most: usize) -> Vec<u8> {
    let left_out = count(&text).saturating_sub(most);
    if left_out > 0 {
        let kept = split(&text).take(most).map(|line| line.len() + 1);
        // The newline after the last of them goes too.
        text.truncate(kept.sum::<usize>().saturating_sub(1));
        omit(&mut text, left_out);
    }
    text
}

/// Says at the end of `text` that `count` lines are not there.
pub(super) fn omit(text: &mut Vec<u8>, count: usize) {
    // Writing to a vector cannot fail.
    let _ = write!(text, "\n\n... {count} lines omitted");
}

/// Returns how many lines `text` has, which is one at the least.
pub(super) fn count(text: &[u8]) -> usize {
    split(text).count()
}

fn split(text: &[u8]) -> impl Iterator<Item = &[u8]> {
    text.split(|byte| *byte == b'\n')
}

#[cfg(test)]
mod tests {
    use super::super::json;
    use super::{cut, numbered};

    #[test]
    fn the_numbers_are_as_wide_as_the_last_one_shown() {
        let ten = "l\n".repeat(9);
        for (text, first, last, want) in [
            ("", 1, usize::MAX, "1|"),
            ("a", 1, usize::MAX, "1|a"),
            ("a\n", 1, usize::MAX, "1|a\n2|"),
            (
                "a\r\n\u{2028}\u{85}\u{c}b",
                1,
                9,
                "1|a\r\n2|\u{2028}\u{85}\u{c}b",
            ),
            (&ten, 8, 9, "8|l\n9|l"),
            (&ten, 9, 10, " 9|l\n10|"),
            (&ten, 10, 99, "10|"),
            (&ten, 11, 99, ""),
            (&ten, 3, 2, ""),
            (&ten, usize::MAX, usize::MAX, ""),
        ] {
            let got = numbered(text.as_bytes(), first, last);
            assert_eq!(json::text(&got), want, "{text:?} from {first} to {last}");
        }
        assert_eq!(numbered(b"\xff\n\0", 1, 2), b"1|\xff\n2|\0");
    }

    // agent-kernel v0.20261203.0 gave the first two for a cap of 2.
    #[test]
    fn a_text_is_cut_after_so_many_lines() {
        for (text, most, want) in [
            ("1\n2\n3", 2, "1\n2\n\n... 1 lines omitted"),
            ("1\n2", 2, "1\n2"),
            ("1\n2\n", 2, "1\n2\n\n... 1 lines omitted"),
            ("\n\n\n", 1, "\n\n... 3 lines omitted"),
            ("", 1, ""),
        ] {
            let got = cut(text.into(), most);
            assert_eq!(json::text(&got), want, "{text:?} to {most}");
        }
    }
}

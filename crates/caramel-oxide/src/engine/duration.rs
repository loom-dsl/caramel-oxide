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

//! Lengths of time in the form a machine writes them, as `1m30s`
//! (srd023-the-run R4.5).

use std::time::Duration;

const NANOS_PER_MICRO: u128 = 1_000;
const NANOS_PER_MILLI: u128 = 1_000_000;
const NANOS_PER_SECOND: u128 = 1_000_000_000;

/// The units a length is written in, with the nanoseconds each has. One that
/// begins as another does comes before it.
const UNITS: [(&str, u128); 8] = [
    ("ns", 1),
    ("us", NANOS_PER_MICRO),
    ("\u{b5}s", NANOS_PER_MICRO),
    ("\u{3bc}s", NANOS_PER_MICRO),
    ("ms", NANOS_PER_MILLI),
    ("s", NANOS_PER_SECOND),
    ("m", 60 * NANOS_PER_SECOND),
    ("h", 3600 * NANOS_PER_SECOND),
];

/// Reads a length longer than nothing: numbers, each with its unit, and no
/// white space. A number may have a fraction.
pub(super) fn parse(text: &str) -> Option<Duration> {
    let mut rest = text.strip_prefix('+').unwrap_or(text);
    let mut nanos: u128 = 0;
    while !rest.is_empty() {
        let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.')?;
        let (number, after) = rest.split_at(end);
        let (unit, size) = UNITS.iter().find(|(unit, _)| after.starts_with(unit))?;
        nanos = nanos.checked_add(scaled(number, *size)?)?;
        rest = &after[unit.len()..];
    }
    let nanos = u64::try_from(nanos).ok().filter(|nanos| *nanos > 0)?;
    Some(Duration::from_nanos(nanos))
}

/// Returns `number` units of `size` nanoseconds, cut to a whole nanosecond.
fn scaled(number: &str, size: u128) -> Option<u128> {
    let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    let digits = |text: &str| match text {
        "" => Some(0),
        text => text.parse::<u128>().ok(),
    };
    // A nanosecond is a part of 3.6e12 of the largest unit, so no digit after
    // the thirteenth has any weight.
    let fraction = &fraction[..fraction.len().min(13)];
    let parts = 10_u128.pow(u32::try_from(fraction.len()).ok()?);
    let whole = digits(whole)?.checked_mul(size)?;
    Some(whole + digits(fraction)? * size / parts)
}

/// Writes a length as agent-kernel does: `1m30s`, `1.5s`, `1h0m0s`, `250ms`.
pub(super) fn write(length: Duration) -> String {
    let nanos = length.as_nanos();
    let (unit, size) = match nanos {
        0 => return "0s".to_owned(),
        1..NANOS_PER_MICRO => ("ns", 1),
        NANOS_PER_MICRO..NANOS_PER_MILLI => ("\u{b5}s", NANOS_PER_MICRO),
        NANOS_PER_MILLI..NANOS_PER_SECOND => ("ms", NANOS_PER_MILLI),
        _ => ("s", NANOS_PER_SECOND),
    };
    let minutes = nanos / (60 * NANOS_PER_SECOND);
    let below = nanos % (60 * NANOS_PER_SECOND);
    let before = match (minutes / 60, minutes % 60) {
        (0, 0) => String::new(),
        (0, minutes) => format!("{minutes}m"),
        (hours, minutes) => format!("{hours}h{minutes}m"),
    };
    let width = size.ilog10() as usize;
    let fraction = match below % size {
        0 => String::new(),
        part => format!(".{part:0width$}").trim_end_matches('0').to_owned(),
    };
    format!("{before}{}{fraction}{unit}", below / size)
}

#[cfg(test)]
mod tests {
    use super::{parse, write};

    /// Returns a length as agent-kernel writes it back, which it did in the
    /// text of a step that ran for longer.
    fn round(text: &str) -> Option<String> {
        parse(text).map(write)
    }

    #[test]
    fn a_length_is_numbers_with_their_units() {
        let cases = [
            ("1m30s", "1m30s"),
            ("1h", "1h0m0s"),
            ("16m", "16m0s"),
            (".5m", "30s"),
            ("1.5m", "1m30s"),
            ("1500ms", "1.5s"),
            ("+1m", "1m0s"),
            ("1us1m", "1m0.000001s"),
            ("100us", "100\u{b5}s"),
            ("1ms", "1ms"),
            ("2.5\u{b5}s", "2.5\u{b5}s"),
            ("7ns", "7ns"),
            ("1.000000000000000000000000000001h", "1h0m0s"),
        ];
        for (text, want) in cases {
            assert_eq!(round(text).as_deref(), Some(want), "{text}");
        }
    }

    #[test]
    fn anything_else_is_no_length() {
        let cases = [
            "",
            "2",
            "0",
            "0s",
            "-1s",
            "1 m",
            "1d",
            "1m 3s",
            "1.5e3s",
            "1M",
            ".s",
            "1.2.3s",
            "s",
            "99999999999999999999h",
        ];
        for text in cases {
            assert_eq!(parse(text), None, "{text}");
        }
    }
}

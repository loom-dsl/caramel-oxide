// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The machine-readable form of a finding, srd018-the-verdict R3.2's JSON
//! object, written from the finding's own fields so a host with no CLI, the
//! wasm32 build's caller among them, gets the records `caramel check
//! --format json` writes.
//!
//! The core names no serde (decision 4 keeps its manifest small), and the
//! record holds only strings and non-negative integers, so it is written
//! here by hand. Strings escape as `serde_json` escapes them, a quotation
//! mark, a reverse solidus, and each control character below U+0020, the
//! last as `\b`, `\t`, `\n`, `\f`, `\r`, or `\u00xx` in lowercase hex, so
//! the record is byte for byte the one the CLI writes.

use std::fmt::Write;

use crate::finding::{Finding, Step};
use crate::syntax::Position;

/// The lowercase hex digits a `\u00xx` escape writes.
const HEX: &[u8; 16] = b"0123456789abcdef";

/// Returns the finding as R3.2's JSON object on one line, with no line feed:
/// `statement`, `file`, `start` and `end` each holding `line` and `column`,
/// `node` as an array of keyname strings and index integers, and `message`,
/// in that order.
#[must_use]
pub fn json_line(finding: &Finding) -> String {
    let mut line = String::from("{\"statement\":");
    string(&mut line, finding.statement().id());
    line.push_str(",\"file\":");
    string(&mut line, finding.file());
    line.push_str(",\"start\":");
    position(&mut line, finding.span().start());
    line.push_str(",\"end\":");
    position(&mut line, finding.span().end());
    line.push_str(",\"node\":[");
    for (index, step) in finding.node().steps().iter().enumerate() {
        if index > 0 {
            line.push(',');
        }
        match step {
            Step::Key(key) => string(&mut line, key),
            Step::Index(at) => line.push_str(&at.to_string()),
        }
    }
    line.push_str("],\"message\":");
    string(&mut line, finding.message());
    line.push('}');
    line
}

/// Returns the findings as JSON Lines, each record on its own line ending in
/// a line feed, in the order given; no finding gives the empty string.
#[must_use]
pub fn json_lines(findings: &[Finding]) -> String {
    findings
        .iter()
        .map(|finding| json_line(finding) + "\n")
        .collect()
}

fn position(line: &mut String, at: Position) {
    // Writing to a String cannot fail.
    let _ = write!(
        line,
        "{{\"line\":{},\"column\":{}}}",
        at.line(),
        at.column()
    );
}

/// Writes `text` as a JSON string.
fn string(line: &mut String, text: &str) {
    line.push('"');
    for character in text.chars() {
        match character {
            '"' => line.push_str("\\\""),
            '\\' => line.push_str("\\\\"),
            '\u{8}' => line.push_str("\\b"),
            '\t' => line.push_str("\\t"),
            '\n' => line.push_str("\\n"),
            '\u{c}' => line.push_str("\\f"),
            '\r' => line.push_str("\\r"),
            control if control < ' ' => {
                // Below U+0020, so the character is one byte.
                let byte = usize::from(u8::try_from(control).unwrap_or_default());
                line.push_str("\\u00");
                line.push(char::from(HEX[byte >> 4]));
                line.push(char::from(HEX[byte & 0xf]));
            }
            other => line.push(other),
        }
    }
    line.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::findings;
    use crate::model::gather;

    /// A machine whose transition, on line 9, leads to a state named with a
    /// quotation mark, a reverse solidus, a tab, and a control character.
    const MACHINE: &str = "kind: machine\nschema_version: 1\nname: m\ninitial_state: Idle\n\
                           terminal_states: [Done]\nstates: [Idle, {name: Done, run_status: succeeded}]\n\
                           signals: [Seed]\ntransitions:\n  - {state: Idle, signal: Seed, next: \"G\\\"o\\\\n\\te\\u0001\"}\n";

    #[test]
    fn a_record_holds_r3_2_s_fields_in_order() {
        let set = gather("m.yaml", &[("m.yaml", MACHINE)]);
        let lines = json_lines(&findings(&set));
        let expected = concat!(
            r#"{"statement":"R-MACH-011","file":"m.yaml","start":{"line":9,"column":39},"#,
            r#""end":{"line":9,"column":57},"node":["transitions",0,"next"],"#,
            r#""message":"`G\"o\\n\te\u0001` names no state the machine declares"}"#,
            "\n"
        );
        assert_eq!(lines, expected);
    }

    #[test]
    fn no_finding_writes_nothing() {
        assert_eq!(json_lines(&[]), "");
    }
}

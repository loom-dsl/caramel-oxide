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

//! The machine-readable form of a finding, srd018-the-verdict R3.2's JSON
//! object, written from the finding's own fields so a host with no CLI, the
//! wasm32 build's caller among them, gets the records `caramel check
//! --format json` writes.
//!
//! The core names no serde derive (decision 2): `serde_json`, which it has
//! for a step's output, writes each string and the node path, and the object
//! is laid out here, its fields in R3.2's order, which a `serde_json` map
//! would sort.

use serde_json::Value;

use crate::finding::{Finding, Step};

/// Returns the finding as R3.2's JSON object on one line, with no line feed:
/// `statement`, `file`, `start` and `end` each holding `line` and `column`,
/// `node` as an array of keyname strings and index integers, and `message`,
/// in that order.
#[must_use]
pub fn json_line(finding: &Finding) -> String {
    let (start, end) = (finding.span().start(), finding.span().end());
    let node = finding.node().steps().iter().map(|step| match step {
        Step::Key(key) => Value::from(key.as_str()),
        Step::Index(at) => Value::from(*at),
    });
    format!(
        "{{\"statement\":{},\"file\":{},\"start\":{{\"line\":{},\"column\":{}}},\
         \"end\":{{\"line\":{},\"column\":{}}},\"node\":{},\"message\":{}}}",
        Value::from(finding.statement().id()),
        Value::from(finding.file()),
        start.line(),
        start.column(),
        end.line(),
        end.column(),
        Value::Array(node.collect()),
        Value::from(finding.message()),
    )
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

#[cfg(test)]
mod tests {
    use std::fmt::Write;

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
    fn a_record_reads_back_as_the_finding_s_fields() {
        // A state named with every control character, a quotation mark, a
        // reverse solidus, a solidus, DEL, and a letter beyond ASCII.
        let controls = (0..0x20_u8).fold(String::new(), |mut controls, byte| {
            // Writing to a String cannot fail.
            let _ = write!(controls, "\\x{byte:02x}");
            controls
        });
        let name = format!("{controls}\\\"\\\\/\\x7fé");
        let text = MACHINE.replace("\"G\\\"o\\\\n\\te\\u0001\"", &format!("\"{name}\""));
        let set = gather("m.yaml", &[("m.yaml", &text)]);
        let found = findings(&set);
        assert!(
            found
                .iter()
                .any(|f| f.message().contains("\u{1f}\"\\/\u{7f}é"))
        );
        for finding in &found {
            let line = json_line(finding);
            let read: Value = serde_json::from_str(&line).unwrap_or_default();
            assert_eq!(read["message"], finding.message(), "{line}");
            assert_eq!(read["file"], finding.file(), "{line}");
        }
    }

    #[test]
    fn no_finding_writes_nothing() {
        assert_eq!(json_lines(&[]), "");
    }
}

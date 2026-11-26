// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Reads a foundation document from its Markdown.
//!
//! The road map and the specifications index are written in the program's
//! format (`docs/constitutions/design.md`): YAML front matter, then fields
//! marked by `<!-- field: name -->` comments, and in the road map releases
//! marked by `<!-- release: 00.0 | status: specified -->` with a
//! `## 00.0 - Name` heading. The conversion to YAML writes the same document
//! under the same names, so either copy deserializes into one model.
//!
//! Only the slice the audit reads is understood: the front matter, each
//! field's first table as a list of rows, and each release's version, name,
//! status, and tables. Prose and bullet-list fields are skipped. A
//! `form: "typed table"` field holds YAML values in its cells, so `"00.0"`
//! stays a string and `[a, b]` is a list; any other table holds text.

use serde_yaml::{Mapping, Value};

/// Reads a Markdown foundation document into the tree its YAML copy holds.
///
/// # Errors
///
/// Returns the parse error when the front matter is not YAML. Every other
/// shape is read leniently: a missing field surfaces when the tree is
/// deserialized into its document kind.
pub fn read(text: &str) -> Result<Value, serde_yaml::Error> {
    let (front, body) = split_front_matter(text);
    let mut top = match front {
        Some(yaml) => match serde_yaml::from_str::<Value>(yaml)? {
            Value::Mapping(map) => map,
            _ => Mapping::new(),
        },
        None => Mapping::new(),
    };

    let mut reader = Reader::default();
    for line in body.lines() {
        reader.line(line.trim(), &mut top);
    }
    reader.finish(&mut top);
    Ok(Value::Mapping(top))
}

/// Splits `---` delimited front matter from the rest of the document.
fn split_front_matter(text: &str) -> (Option<&str>, &str) {
    let Some(rest) = text.strip_prefix("---\n") else {
        return (None, text);
    };
    match rest.find("\n---\n") {
        Some(end) => (Some(&rest[..end]), &rest[end + "\n---\n".len()..]),
        None => (None, text),
    }
}

/// The field a table belongs to, and whether its cells are YAML values.
struct Field {
    name: String,
    typed: bool,
}

/// A table being read: its header, then its rows.
#[derive(Default)]
struct Table {
    header: Vec<String>,
    rows: Vec<Value>,
}

/// Walks the body line by line, gathering tables into fields and releases.
#[derive(Default)]
struct Reader {
    field: Option<Field>,
    table: Option<Table>,
    release: Option<Mapping>,
    releases: Vec<Value>,
}

impl Reader {
    fn line(&mut self, line: &str, top: &mut Mapping) {
        if let Some(marker) = marker(line) {
            self.marker(&marker, top);
        } else if line.starts_with('|') {
            self.row(line);
        } else {
            self.end_table(top);
            if let Some(heading) = line.strip_prefix("## ") {
                self.heading(heading);
            }
        }
    }

    fn marker(&mut self, pairs: &[(String, String)], top: &mut Mapping) {
        let Some((kind, value)) = pairs.first() else {
            return;
        };
        match kind.as_str() {
            "field" => {
                self.end_table(top);
                let typed = pairs
                    .iter()
                    .any(|(k, v)| k == "form" && v.trim_matches('"') == "typed table");
                self.field = Some(Field {
                    name: value.clone(),
                    typed,
                });
            }
            "release" => {
                self.end_table(top);
                self.end_release();
                let mut release = Mapping::new();
                release.insert("version".into(), Value::String(value.clone()));
                for (k, v) in &pairs[1..] {
                    release.insert(Value::String(k.clone()), Value::String(v.clone()));
                }
                self.release = Some(release);
                self.field = None;
            }
            _ => {}
        }
    }

    /// Names the open release from its `## 00.0 - Name` heading.
    fn heading(&mut self, heading: &str) {
        if let Some(release) = &mut self.release
            && !release.contains_key("name")
            && let Some((_, name)) = heading.split_once(" - ")
        {
            release.insert("name".into(), Value::String(name.trim().to_string()));
        }
    }

    fn row(&mut self, line: &str) {
        let typed = self.field.as_ref().is_some_and(|f| f.typed);
        let cells = cells(line);
        let table = self.table.get_or_insert_with(Table::default);
        if table.header.is_empty() {
            table.header = cells;
        } else if !cells.iter().all(|c| is_separator(c)) {
            let mut row = Mapping::new();
            for (key, cell) in table.header.iter().zip(cells) {
                row.insert(Value::String(key.clone()), value(&cell, typed));
            }
            table.rows.push(Value::Mapping(row));
        }
    }

    /// Files a finished table under its field, in the open release if any.
    fn end_table(&mut self, top: &mut Mapping) {
        let Some(table) = self.table.take() else {
            return;
        };
        let Some(field) = &self.field else {
            return;
        };
        let target = self.release.as_mut().unwrap_or(top);
        let key = Value::String(field.name.clone());
        if !target.contains_key(&key) {
            target.insert(key, Value::Sequence(table.rows));
        }
    }

    fn end_release(&mut self) {
        if let Some(release) = self.release.take() {
            self.releases.push(Value::Mapping(release));
        }
    }

    fn finish(mut self, top: &mut Mapping) {
        self.end_table(top);
        self.end_release();
        if !self.releases.is_empty() {
            top.insert("releases".into(), Value::Sequence(self.releases));
        }
    }
}

/// Reads a `<!-- key: value | key: value -->` marker into its pairs.
///
/// A comment with no `key: value` pair, such as the copyright line, is not a
/// marker.
fn marker(line: &str) -> Option<Vec<(String, String)>> {
    let inner = line.strip_prefix("<!--")?.strip_suffix("-->")?.trim();
    let pairs: Vec<(String, String)> = inner
        .split('|')
        .filter_map(|pair| {
            let (k, v) = pair.split_once(':')?;
            Some((k.trim().to_string(), v.trim().to_string()))
        })
        .collect();
    (!pairs.is_empty()).then_some(pairs)
}

/// Splits a table row into its cells, honouring `\|` inside a cell.
fn cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cell.push('|');
                chars.next();
            }
            '|' => out.push(std::mem::take(&mut cell).trim().to_string()),
            _ => cell.push(c),
        }
    }
    out.push(cell.trim().to_string());
    out
}

/// A separator cell, such as `---` or `:---:`.
fn is_separator(cell: &str) -> bool {
    let dashes = cell.trim_matches(':');
    dashes.len() >= 3 && dashes.chars().all(|c| c == '-')
}

/// A cell's value: a link reads as its text, a typed cell as YAML.
fn value(cell: &str, typed: bool) -> Value {
    let text = link_text(cell).unwrap_or(cell);
    if typed {
        serde_yaml::from_str(text).unwrap_or_else(|_| Value::String(text.to_string()))
    } else {
        Value::String(text.to_string())
    }
}

/// The text of a cell that is one Markdown link, `[text](target)`.
fn link_text(cell: &str) -> Option<&str> {
    let rest = cell.strip_prefix('[')?;
    let (text, target) = rest.split_once("](")?;
    (target.ends_with(')') && !target[..target.len() - 1].contains(')')).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROADMAP: &str = "---\nid: program-roadmap\ntitle: Road Map\n---\n\
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->\n\
<!-- SPDX-License-Identifier: MIT -->\n\n\
<!-- field: overview -->\n## Overview\n\nProse | with a pipe.\n\n\
<!-- release: 00.0 | status: specified -->\n## 00.0 - Core Engine\n\nWhat it delivers.\n\n\
<!-- field: srds -->\n### SRDs\n\n- srd001-machine-core\n\n\
<!-- field: use_cases -->\n### Use cases\n\n\
| id | summary | status |\n| --- | --- | --- |\n\
| rel00.0-uc001-load | Load a machine \\| validate it | specified |\n\n\
<!-- release: 01.1 | status: specified -->\n## 01.1 - Boundary Tool\n\n\
<!-- field: proof -->\n### Proof\n\n- cargo xtask audit\n";

    const SPECS: &str = "---\nid: program-specifications\n---\n\n\
<!-- field: srd_index -->\n## SRD index\n\n\
| id | path | title | release |\n| --- | --- | --- | --- |\n\
| [srd001-subsystem](specs/software-requirements/srd001-subsystem.md) | docs/specs/software-requirements/srd001-subsystem.md | Subsystem | 99.0 |\n\
| srd002-tool | docs/specs/software-requirements/srd002-tool.yaml | Tool | 00.2 |\n\n\
<!-- field: test_suite_index | form: \"typed table\" -->\n## Test suite index\n\n\
| id | title | release | test_case_count | traces | path |\n| --- | --- | --- | --- | --- | --- |\n\
| test-rel-00.0 | Suite | \"00.0\" | 14 | [rel00.0-uc001-load, rel00.0-uc002-run] | docs/specs/test-suites/test-rel-00.0.yaml |\n";

    fn get<'a>(value: &'a Value, key: &str) -> &'a Value {
        value.get(key).unwrap_or_else(|| panic!("{key} is absent"))
    }

    #[test]
    fn reads_the_front_matter() {
        let doc = read(ROADMAP).expect("reads");
        assert_eq!(get(&doc, "id").as_str(), Some("program-roadmap"));
    }

    #[test]
    fn reads_each_release_with_its_name_status_and_tables() {
        let doc = read(ROADMAP).expect("reads");
        let releases = get(&doc, "releases").as_sequence().expect("a list");
        assert_eq!(releases.len(), 2);
        let first = &releases[0];
        assert_eq!(get(first, "version").as_str(), Some("00.0"));
        assert_eq!(get(first, "name").as_str(), Some("Core Engine"));
        assert_eq!(get(first, "status").as_str(), Some("specified"));
        let use_cases = get(first, "use_cases").as_sequence().expect("a list");
        assert_eq!(
            get(&use_cases[0], "id").as_str(),
            Some("rel00.0-uc001-load")
        );
        assert_eq!(
            get(&use_cases[0], "summary").as_str(),
            Some("Load a machine | validate it")
        );
        assert!(
            releases[1].get("use_cases").is_none(),
            "a release with no use case table has no use_cases"
        );
    }

    #[test]
    fn a_link_cell_reads_as_its_text() {
        let doc = read(SPECS).expect("reads");
        let srds = get(&doc, "srd_index").as_sequence().expect("a list");
        assert_eq!(srds.len(), 2);
        assert_eq!(get(&srds[0], "id").as_str(), Some("srd001-subsystem"));
        assert_eq!(get(&srds[1], "release").as_str(), Some("00.2"));
    }

    #[test]
    fn a_typed_table_holds_yaml_values() {
        let doc = read(SPECS).expect("reads");
        let suites = get(&doc, "test_suite_index").as_sequence().expect("a list");
        let suite = &suites[0];
        assert_eq!(get(suite, "release").as_str(), Some("00.0"));
        assert_eq!(get(suite, "test_case_count").as_u64(), Some(14));
        let traces = get(suite, "traces").as_sequence().expect("a list");
        assert_eq!(traces.len(), 2);
    }

    #[test]
    fn a_comment_without_a_pair_is_not_a_marker() {
        assert!(marker("<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->").is_none());
        assert_eq!(
            marker("<!-- release: 00.0 | status: specified -->").map(|p| p.len()),
            Some(2)
        );
    }

    #[test]
    fn bad_front_matter_is_an_error() {
        assert!(read("---\nid: [unclosed\n---\nbody\n").is_err());
    }
}

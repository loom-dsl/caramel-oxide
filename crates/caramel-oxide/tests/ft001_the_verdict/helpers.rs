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

//! Shared support: the vendored specification, a text outline of a parsed
//! tree for snapshots, and the span convention checked node by node.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use caramel_oxide::syntax::{Content, Entry, EventKind, Node, ScalarStyle, Span, Tree};

/// The byte-order mark a YAML text may open with, which no column counts.
const BYTE_ORDER_MARK: char = '\u{feff}';

/// Returns the vendored v2.0/ directory, which language.yaml's paths are
/// relative to.
pub fn spec_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/loom-specification/v2.0")
}

/// Reads one file of the vendored specification, by its path under v2.0/.
pub fn read_spec(path: &str) -> String {
    let full = spec_dir().join(path);
    fs::read_to_string(&full)
        .unwrap_or_else(|error| panic!("the vendored copy holds {}: {error}", full.display()))
}

/// Lists every YAML file of the vendored specification, by its path under
/// v2.0/, in order.
pub fn spec_yaml_files() -> Vec<String> {
    let mut files = Vec::new();
    collect_yaml(&spec_dir(), "", &mut files);
    files.sort();
    files
}

/// Returns every fixture language.yaml holds valid for an active statement,
/// as the statement's id and the fixture's path under v2.0/.
pub fn valid_fixtures() -> Vec<(String, String)> {
    let text = read_spec("language.yaml");
    let tree = caramel_oxide::syntax::parse(&text).expect("language.yaml is YAML");
    let root = tree.root().expect("language.yaml holds a document");
    let statements = entry(root, "statements").expect("language.yaml lists statements");
    let mut valid = Vec::new();
    for statement in items(statements) {
        if entry(statement, "status").is_some() {
            continue;
        }
        let id = entry(statement, "id")
            .and_then(scalar)
            .expect("a statement has an id");
        for evidence in entry(statement, "acceptance")
            .map(items)
            .unwrap_or_default()
        {
            let fixture = entry(evidence, "assertion").and_then(scalar) == Some("fixture");
            let holds = entry(evidence, "verdict").and_then(scalar) == Some("valid");
            if let (true, true, Some(path)) =
                (fixture, holds, entry(evidence, "path").and_then(scalar))
            {
                valid.push((id.to_owned(), path.to_owned()));
            }
        }
    }
    valid
}

/// Renders a tree as an outline, one node per line, then its events.
pub fn render(tree: &Tree) -> String {
    let mut out = String::new();
    match tree.root() {
        Some(root) => render_node(&mut out, 0, "root", root),
        None => out.push_str("no document\n"),
    }
    if tree.events().is_empty() {
        out.push_str("events: none\n");
        return out;
    }
    out.push_str("events:\n");
    for event in tree.events() {
        let line = format!("  {} {}", describe(event.kind()), at(event.span()));
        out.push_str(&line);
        out.push('\n');
    }
    out
}

/// Asserts srd018-the-verdict R2.3's convention on every span of `tree`,
/// against line and column counts made afresh from `text`, and that every
/// node lies inside the one that holds it.
pub fn assert_spans_hold(name: &str, text: &str, tree: &Tree) {
    if let Some(root) = tree.root() {
        check_node(name, text, root, None);
    }
    for event in tree.events() {
        check_span(name, text, event.span());
    }
}

/// Writes a span as its start and end line and column, then its byte range.
pub fn at(span: Span) -> String {
    let (start, end) = (span.start(), span.end());
    format!(
        "{}:{}-{}:{} @{}..{}",
        start.line(),
        start.column(),
        end.line(),
        end.column(),
        start.offset(),
        end.offset()
    )
}

fn entry<'n>(node: &'n Node, key: &str) -> Option<&'n Node> {
    let Content::Mapping(entries) = node.content() else {
        return None;
    };
    entries
        .iter()
        .find(|entry| scalar(entry.key()) == Some(key))
        .map(Entry::value)
}

fn items(node: &Node) -> &[Node] {
    match node.content() {
        Content::Sequence(items) => items,
        _ => &[],
    }
}

fn scalar(node: &Node) -> Option<&str> {
    match node.content() {
        Content::Scalar(scalar) => Some(scalar.text()),
        _ => None,
    }
}

fn collect_yaml(dir: &Path, prefix: &str, files: &mut Vec<String>) {
    let entries = fs::read_dir(dir).expect("the vendored copy lists");
    for entry in entries {
        let entry = entry.expect("the vendored copy lists");
        let name = entry
            .file_name()
            .into_string()
            .expect("vendored names are UTF-8");
        let path = format!("{prefix}{name}");
        if entry.path().is_dir() {
            collect_yaml(&entry.path(), &format!("{path}/"), files);
        } else if Path::new(&name).extension() == Some("yaml".as_ref()) {
            files.push(path);
        }
    }
}

fn render_node(out: &mut String, depth: usize, role: &str, node: &Node) {
    let what = match node.content() {
        Content::Scalar(scalar) => format!("{:?} {:?}", scalar.style(), scalar.text()),
        Content::Sequence(items) => format!("sequence of {}", items.len()),
        Content::Mapping(entries) => format!("mapping of {}", entries.len()),
        Content::Alias(name) => format!("alias {name}"),
    };
    let mut line = format!("{}{role}: {what} {}", "  ".repeat(depth), at(node.span()));
    if let Some(anchor) = node.anchor() {
        // Writing to a String cannot fail.
        let _ = write!(line, ", anchor {} {}", anchor.name(), at(anchor.span()));
    }
    if let Some(tag) = node.tag() {
        let _ = write!(line, ", tag {} {}", tag.name(), at(tag.span()));
    }
    out.push_str(&line);
    out.push('\n');
    match node.content() {
        Content::Sequence(items) => {
            for (index, item) in items.iter().enumerate() {
                render_node(out, depth + 1, &format!("[{index}]"), item);
            }
        }
        Content::Mapping(entries) => {
            for entry in entries {
                render_node(out, depth + 1, "key", entry.key());
                render_node(out, depth + 1, "value", entry.value());
            }
        }
        Content::Scalar(_) | Content::Alias(_) => {}
    }
}

fn describe(kind: &EventKind) -> String {
    match kind {
        EventKind::DuplicateKey { key, first } => {
            format!("duplicate key {key:?}, first {}", at(*first))
        }
        EventKind::Anchor { name } => format!("anchor {name}"),
        EventKind::Alias { name, anchor } => format!("alias {name}, anchor {}", at(*anchor)),
        EventKind::MergeKey => "merge key".to_owned(),
        EventKind::Tag { name } => format!("tag {name}"),
        EventKind::ExtraDocument => "extra document".to_owned(),
    }
}

fn check_node(name: &str, text: &str, node: &Node, parent: Option<Span>) {
    let span = node.span();
    check_span(name, text, span);
    if let Some(parent) = parent {
        assert!(
            parent.start() <= span.start() && span.end() <= parent.end(),
            "{name}: the node at {} lies outside its parent at {}",
            at(span),
            at(parent)
        );
    }
    for property in node.anchor().into_iter().chain(node.tag()) {
        check_span(name, text, property.span());
        assert!(
            span.start() <= property.span().start() && property.span().end() <= span.end(),
            "{name}: the property at {} lies outside its node at {}",
            at(property.span()),
            at(span)
        );
    }
    check_written(name, text, node);
    let children: Vec<&Node> = match node.content() {
        Content::Sequence(items) => items.iter().collect(),
        Content::Mapping(entries) => entries.iter().flat_map(|e| [e.key(), e.value()]).collect(),
        Content::Scalar(_) | Content::Alias(_) => Vec::new(),
    };
    for child in children {
        check_node(name, text, child, Some(span));
    }
}

/// Asserts that a scalar's or an alias's span covers what was written for it.
fn check_written(name: &str, text: &str, node: &Node) {
    let written = &text[node.span().bytes()];
    if node.anchor().is_some() || node.tag().is_some() {
        return;
    }
    let holds = match node.content() {
        Content::Scalar(scalar) => match scalar.style() {
            ScalarStyle::Plain => written.contains('\n') || written == scalar.text(),
            ScalarStyle::SingleQuoted => written.starts_with('\'') && written.ends_with('\''),
            ScalarStyle::DoubleQuoted => written.starts_with('"') && written.ends_with('"'),
            ScalarStyle::Literal | ScalarStyle::Folded => {
                written.starts_with(['|', '>']) && !written.ends_with(char::is_whitespace)
            }
        },
        Content::Alias(alias) => written == format!("*{alias}"),
        Content::Sequence(_) | Content::Mapping(_) => true,
    };
    assert!(
        holds,
        "{name}: the span {} covers {written:?}",
        at(node.span())
    );
}

fn check_span(name: &str, text: &str, span: Span) {
    let (start, end) = (span.start(), span.end());
    assert!(
        start <= end,
        "{name}: the span {} ends before it starts",
        at(span)
    );
    for position in [start, end] {
        let offset = position.offset();
        assert!(
            text.is_char_boundary(offset),
            "{name}: {offset} is inside a character"
        );
        assert_eq!(
            (position.line(), position.column()),
            line_and_column(text, offset),
            "{name}: the line and column of byte {offset}"
        );
    }
}

/// Counts the line and column of a byte offset from the text alone: a line
/// after each line feed, a column per character since it, and none for a
/// byte-order mark opening the text.
fn line_and_column(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..offset];
    let line = before.matches('\n').count() + 1;
    let line_start = before.rfind('\n').map_or(0, |index| index + 1);
    let mut column = before[line_start..].chars().count() + 1;
    if line == 1 && before.starts_with(BYTE_ORDER_MARK) {
        column -= 1;
    }
    (line, column)
}

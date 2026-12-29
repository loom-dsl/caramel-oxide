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

//! The parse: saphyr-parser's event stream folded into the spanned tree.
//!
//! The fold keeps its own stack of open collections rather than recursing,
//! and it bounds how deep that stack may grow: the tree it returns, and every
//! walk over it, recurses once per level, so an unbounded depth would let a
//! small text exhaust the call stack of whatever reads the tree.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::iter::Peekable;
use std::str::Chars;

use saphyr_parser::{
    Event as ParserEvent, Parser, ScalarStyle as ParserStyle, ScanError, Span as ParserSpan,
    Tag as ParserTag,
};

use super::event::{Event, EventKind};
use super::span::{Locator, Position, Replaced, Span};
use super::tree::{Content, Entry, Node, Property, Scalar, ScalarStyle, Tree};

/// The key a merge key is written as.
const MERGE_KEY: &str = "<<";

/// The sigil that opens an anchor.
const ANCHOR_SIGIL: char = '&';

/// The sigil that opens a tag.
const TAG_SIGIL: char = '!';

/// The characters, besides white space, that end an anchor or a tag.
const FLOW_INDICATORS: [char; 5] = [',', '[', ']', '{', '}'];

/// The most collections a node may sit inside. saphyr-parser already refuses
/// flow collections nested past 255; block collections, which it does not
/// bound, are held to about the same.
const MAX_DEPTH: usize = 256;

// saphyr-parser's own guarantees rule out the conditions below. The text is
// untrusted input, so the fold reports them as errors rather than panicking.
const UNKNOWN_ANCHOR: &str = "an alias names an anchor the parser never reported";
const MISPLACED_PROPERTY: &str = "a node's anchor or tag is not where the parser placed the node";
const UNOPENED_COLLECTION: &str = "a collection ended that the parser never started";
const DANGLING_KEY: &str = "a mapping ended between a key and its value";

/// Text that is not well-formed YAML, and where the parser stopped reading it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("parsing yaml at line {}, column {}: {}", .at.line(), .at.column(), .reason)]
pub struct SyntaxError {
    at: Position,
    reason: String,
}

/// The fold's state between two parser events.
struct Builder<'t> {
    text: &'t str,
    locator: Locator,
    stack: Vec<Frame>,
    documents: usize,
    root: Option<Node>,
    events: Vec<Event>,
    /// The span of each anchor, by the id saphyr-parser gave it.
    anchors: BTreeMap<usize, Span>,
}

/// A collection the parser has opened and not yet closed.
struct Frame {
    start: Position,
    /// The end of the last node the collection took so far.
    end: Position,
    properties: Properties,
    collection: Collection,
}

/// The nodes an open collection has taken so far. A mapping is boxed: the
/// key it holds while waiting for the value makes it far the larger.
enum Collection {
    Sequence(Vec<Node>),
    Mapping(Box<Mapping>),
}

/// An open mapping: its entries, a key waiting for its value, and the text of
/// every scalar key so far with where it first occurred.
#[derive(Default)]
struct Mapping {
    entries: Vec<Entry>,
    key: Option<Node>,
    seen: BTreeMap<String, Span>,
}

/// The anchor and the tag written on a node.
#[derive(Default)]
struct Properties {
    anchor: Option<Property>,
    tag: Option<Property>,
}

/// A property found in the text, from its sigil, in character indices.
struct Written {
    sigil: char,
    start: usize,
    end: usize,
}

/// Parses YAML text into its spanned tree.
///
/// The whole stream is parsed. The tree's root is the first document's, and
/// every later document is reported as an [`EventKind::ExtraDocument`]; the
/// duplicate keys, anchors, aliases, merge keys, and tags of every document
/// are reported as events too, in source order. Nothing is resolved and no
/// alias is expanded, so the tree is never larger than the text.
///
/// # Errors
///
/// Returns a [`SyntaxError`] when the text is not well-formed YAML, placed
/// where the parser stopped (srd018-the-verdict R1.6).
pub fn parse(text: &str) -> Result<Tree, SyntaxError> {
    fold(text, Locator::new(text))
}

/// Parses `text`, made from `written` by replacing each of `replaced` in
/// order, into a tree whose spans, events, and errors are positions in
/// `written`: one within a replaced stretch is the span of what it stands for
/// (srd023-the-run R11.4).
///
/// # Errors
///
/// Returns a [`SyntaxError`] when `text` is not well-formed YAML, placed in
/// `written`.
pub fn parse_replaced(
    text: &str,
    written: &str,
    replaced: &[Replaced],
) -> Result<Tree, SyntaxError> {
    fold(text, Locator::replaced(text, written, replaced))
}

fn fold(text: &str, locator: Locator) -> Result<Tree, SyntaxError> {
    let mut builder = Builder::new(text, locator);
    for item in Parser::new_from_str(text) {
        let (event, span) = item.map_err(|error| builder.scan_error(&error))?;
        builder.on_event(event, span)?;
    }
    Ok(builder.finish())
}

impl SyntaxError {
    /// Returns the position where the parser stopped.
    #[must_use]
    pub fn position(&self) -> Position {
        self.at
    }

    /// Returns the span that starts and ends where the parser stopped, the
    /// span R1.6 gives the finding.
    #[must_use]
    pub fn span(&self) -> Span {
        Span::point(self.at)
    }

    /// Returns the parser's account of what it found there.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }
}

impl<'t> Builder<'t> {
    fn new(text: &'t str, locator: Locator) -> Self {
        Self {
            text,
            locator,
            stack: Vec::new(),
            documents: 0,
            root: None,
            events: Vec::new(),
            anchors: BTreeMap::new(),
        }
    }

    fn on_event(&mut self, event: ParserEvent<'_>, span: ParserSpan) -> Result<(), SyntaxError> {
        let (start, end) = (span.start.index(), span.end.index());
        match event {
            ParserEvent::DocumentStart(_) => self.start_document(start),
            ParserEvent::Scalar(value, style, anchor, tag) => {
                let properties = self.properties(start, anchor, tag.as_deref())?;
                let node = self.scalar(value, style, properties, start, end);
                self.attach(node);
            }
            ParserEvent::Alias(anchor) => {
                let node = self.alias(anchor, start, end)?;
                self.attach(node);
            }
            ParserEvent::SequenceStart(anchor, tag) => {
                let properties = self.properties(start, anchor, tag.as_deref())?;
                self.open(Collection::Sequence(Vec::new()), properties, start)?;
            }
            ParserEvent::MappingStart(anchor, tag) => {
                let properties = self.properties(start, anchor, tag.as_deref())?;
                self.open(Collection::Mapping(Box::default()), properties, start)?;
            }
            ParserEvent::SequenceEnd | ParserEvent::MappingEnd => {
                let node = self.close(start, end)?;
                self.attach(node);
            }
            ParserEvent::Nothing
            | ParserEvent::StreamStart
            | ParserEvent::StreamEnd
            | ParserEvent::DocumentEnd => {}
        }
        Ok(())
    }

    /// Counts a document, reporting each after the first where it begins.
    fn start_document(&mut self, start: usize) {
        self.documents += 1;
        if self.documents > 1 {
            let at = Span::point(self.locator.position(start));
            self.events.push(Event::new(EventKind::ExtraDocument, at));
        }
    }

    fn scalar(
        &self,
        value: Cow<'_, str>,
        style: ParserStyle,
        properties: Properties,
        start: usize,
        end: usize,
    ) -> Node {
        let style = ScalarStyle::from(style);
        let end = match style {
            ScalarStyle::Literal | ScalarStyle::Folded => {
                self.locator.trim_end(self.text, start, end)
            }
            // An empty value with no property is written as no character at
            // all, so it covers none, at the place the parser gave it.
            ScalarStyle::Plain if value.is_empty() && properties.is_empty() => start,
            _ => end,
        };
        let content = Content::Scalar(Scalar::new(value.into_owned(), style));
        let span = self.locator.span(start, end);
        Node::new(span, properties.anchor, properties.tag, content)
    }

    fn alias(&mut self, anchor: usize, start: usize, end: usize) -> Result<Node, SyntaxError> {
        let Some(&target) = self.anchors.get(&anchor) else {
            return Err(self.error_at(start, UNKNOWN_ANCHOR));
        };
        let span = self.locator.span(start, end);
        // The alias is written as its sigil, `*`, and the anchor's name.
        let name = self.locator.slice(self.text, start + 1, end).to_owned();
        let kind = EventKind::Alias {
            name: name.clone(),
            anchor: target,
        };
        self.events.push(Event::new(kind, span));
        Ok(Node::new(span, None, None, Content::Alias(name)))
    }

    fn open(
        &mut self,
        collection: Collection,
        properties: Properties,
        start: usize,
    ) -> Result<(), SyntaxError> {
        if self.stack.len() == MAX_DEPTH {
            let reason = format!("collections nest deeper than {MAX_DEPTH}");
            return Err(self.error_at(start, &reason));
        }
        let at = self.locator.position(start);
        self.stack.push(Frame {
            start: at,
            end: at,
            properties,
            collection,
        });
        Ok(())
    }

    fn close(&mut self, start: usize, end: usize) -> Result<Node, SyntaxError> {
        let Some(frame) = self.stack.pop() else {
            return Err(self.error_at(start, UNOPENED_COLLECTION));
        };
        // A flow collection's end event covers its closing bracket, and no
        // block collection's covers a character: a block collection ends with
        // the last node it holds.
        let last = if end > start {
            self.locator.position_end(end)
        } else {
            frame.end
        };
        let content = match frame.collection {
            Collection::Sequence(items) => Content::Sequence(items),
            Collection::Mapping(mapping) if mapping.key.is_none() => {
                Content::Mapping(mapping.entries)
            }
            Collection::Mapping(_) => return Err(self.error_at(start, DANGLING_KEY)),
        };
        let Properties { anchor, tag } = frame.properties;
        Ok(Node::new(
            Span::new(frame.start, last),
            anchor,
            tag,
            content,
        ))
    }

    /// Hands a finished node to the collection that holds it, or makes it the
    /// root when it is the first document's and no collection is open.
    fn attach(&mut self, node: Node) {
        let Some(frame) = self.stack.last_mut() else {
            if self.documents == 1 {
                self.root = Some(node);
            }
            return;
        };
        frame.end = frame.end.max(node.span().end());
        match &mut frame.collection {
            Collection::Sequence(items) => items.push(node),
            Collection::Mapping(mapping) => mapping.attach(node, &mut self.events),
        }
    }

    /// Reads the anchor and the tag the parser reported on the node starting
    /// at `start`, reporting each as an event.
    ///
    /// saphyr-parser reports an anchor by a numeric id and a tag by its
    /// resolved name, and neither by position; both are found in the text,
    /// where the node's span begins with them.
    fn properties(
        &mut self,
        start: usize,
        anchor: usize,
        tag: Option<&ParserTag>,
    ) -> Result<Properties, SyntaxError> {
        let mut properties = Properties::default();
        let expected = usize::from(anchor != 0) + usize::from(tag.is_some());
        for written in self.written_properties(start, expected) {
            let span = self.locator.span(written.start, written.end);
            if written.sigil == ANCHOR_SIGIL && anchor != 0 {
                let name = self
                    .locator
                    .slice(self.text, written.start + 1, written.end);
                self.anchors.insert(anchor, span);
                let reported =
                    self.report(name.to_owned(), span, |name| EventKind::Anchor { name });
                properties.anchor = Some(reported);
            } else if let Some(tag) = tag.filter(|_| written.sigil == TAG_SIGIL) {
                let name = format!("{}{}", tag.handle, tag.suffix);
                properties.tag = Some(self.report(name, span, |name| EventKind::Tag { name }));
            }
        }
        if properties.anchor.is_some() != (anchor != 0) || properties.tag.is_some() != tag.is_some()
        {
            return Err(self.error_at(start, MISPLACED_PROPERTY));
        }
        Ok(properties)
    }

    /// Reports an anchor or a tag as an event and returns it as the property.
    fn report(&mut self, name: String, span: Span, kind: fn(String) -> EventKind) -> Property {
        self.events.push(Event::new(kind(name.clone()), span));
        Property::new(name, span)
    }

    /// Finds up to `expected` properties written from `start`, separated by
    /// white space and comments as YAML allows.
    fn written_properties(&self, start: usize, expected: usize) -> Vec<Written> {
        let mut chars = self
            .locator
            .slice(self.text, start, usize::MAX)
            .chars()
            .peekable();
        let mut index = start;
        let mut found = Vec::new();
        while found.len() < expected {
            match chars.peek().copied() {
                Some(sigil @ (ANCHOR_SIGIL | TAG_SIGIL)) => {
                    let length = property_length(sigil, &mut chars);
                    found.push(Written {
                        sigil,
                        start: index,
                        end: index + length,
                    });
                    index += length;
                }
                Some('#') => index += comment_length(&mut chars),
                Some(c) if is_separator(c) => {
                    chars.next();
                    index += 1;
                }
                _ => break,
            }
        }
        found
    }

    fn finish(mut self) -> Tree {
        // Events are made as nodes start and as keys complete; a stable sort
        // by span puts them in source order.
        self.events.sort_by_key(Event::span);
        Tree::new(self.root, self.events)
    }

    fn scan_error(&self, error: &ScanError) -> SyntaxError {
        SyntaxError {
            at: self.locator.position(error.marker().index()),
            reason: error.info().to_owned(),
        }
    }

    fn error_at(&self, index: usize, reason: &str) -> SyntaxError {
        SyntaxError {
            at: self.locator.position(index),
            reason: reason.to_owned(),
        }
    }
}

impl Mapping {
    /// Takes the mapping's next node: a key, or the value of the key before it.
    fn attach(&mut self, node: Node, events: &mut Vec<Event>) {
        if let Some(key) = self.key.take() {
            self.entries.push(Entry::new(key, node));
        } else {
            self.note_key(&node, events);
            self.key = Some(node);
        }
    }

    /// Reports a scalar key that is a merge key or repeats an earlier key.
    fn note_key(&mut self, key: &Node, events: &mut Vec<Event>) {
        let Content::Scalar(scalar) = key.content() else {
            return;
        };
        let text = scalar.text();
        if scalar.style() == ScalarStyle::Plain && key.tag().is_none() && text == MERGE_KEY {
            events.push(Event::new(EventKind::MergeKey, key.span()));
        }
        if let Some(&first) = self.seen.get(text) {
            let kind = EventKind::DuplicateKey {
                key: text.to_owned(),
                first,
            };
            events.push(Event::new(kind, key.span()));
        } else {
            self.seen.insert(text.to_owned(), key.span());
        }
    }
}

impl Properties {
    fn is_empty(&self) -> bool {
        self.anchor.is_none() && self.tag.is_none()
    }
}

/// Consumes one property, from its sigil, and returns its length in characters.
fn property_length(sigil: char, chars: &mut Peekable<Chars<'_>>) -> usize {
    chars.next();
    let mut length = 1;
    if sigil == TAG_SIGIL && chars.peek() == Some(&'<') {
        // A verbatim tag, `!<...>`, may hold flow indicators; it ends at `>`.
        for c in chars.by_ref() {
            length += 1;
            if c == '>' {
                break;
            }
        }
        return length;
    }
    while chars
        .peek()
        .is_some_and(|&c| !is_separator(c) && !FLOW_INDICATORS.contains(&c))
    {
        chars.next();
        length += 1;
    }
    length
}

/// Consumes a comment up to its line break and returns its length.
fn comment_length(chars: &mut Peekable<Chars<'_>>) -> usize {
    let mut length = 0;
    while chars.peek().is_some_and(|&c| c != '\n' && c != '\r') {
        chars.next();
        length += 1;
    }
    length
}

/// Reports whether `c` separates YAML tokens: a space, a tab, or a line break.
fn is_separator(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n')
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A span as its start line and column and its end line and column.
    type Lines = (usize, usize, usize, usize);

    fn lines(span: Span) -> Lines {
        let (start, end) = (span.start(), span.end());
        (start.line(), start.column(), end.line(), end.column())
    }

    fn parsed(text: &str) -> Tree {
        parse(text).expect("the test text is well-formed YAML")
    }

    fn root(tree: &Tree) -> &Node {
        tree.root().expect("the test text holds a document")
    }

    fn entries(node: &Node) -> &[Entry] {
        match node.content() {
            Content::Mapping(entries) => entries,
            other => panic!("expected a mapping, found {other:?}"),
        }
    }

    fn first_key(root: &Node) -> &Node {
        entries(root)[0].key()
    }

    fn first_value(root: &Node) -> &Node {
        entries(root)[0].value()
    }

    fn second_value(root: &Node) -> &Node {
        entries(root)[1].value()
    }

    /// Names an event's kind and payload, its spans as lines and columns.
    fn label(kind: &EventKind) -> String {
        match kind {
            EventKind::DuplicateKey { key, first } => {
                format!("duplicate {key}, first at {:?}", lines(*first))
            }
            EventKind::Anchor { name } => format!("anchor {name}"),
            EventKind::Alias { name, anchor } => {
                format!("alias {name}, anchor at {:?}", lines(*anchor))
            }
            EventKind::MergeKey => "merge key".to_owned(),
            EventKind::Tag { name } => format!("tag {name}"),
            EventKind::ExtraDocument => "extra document".to_owned(),
        }
    }

    #[test]
    fn a_duplicate_key_surfaces_as_a_located_event() {
        let tree = parsed("name: a\nkind: b\nname: c\n");
        let [event] = tree.events() else {
            panic!("expected one event, found {:?}", tree.events());
        };
        assert_eq!(lines(event.span()), (3, 1, 3, 5));
        assert_eq!(event.span().bytes(), 16..20);
        let EventKind::DuplicateKey { key, first } = event.kind() else {
            panic!("expected a duplicate key, found {:?}", event.kind());
        };
        assert_eq!(key, "name");
        assert_eq!(lines(*first), (1, 1, 1, 5));
        assert_eq!(first.bytes(), 0..4);
        assert_eq!(
            entries(root(&tree)).len(),
            3,
            "the tree keeps the repeated entry"
        );
    }

    #[test]
    fn an_alias_surfaces_as_a_located_event() {
        let tree = parsed("first: &shared {a: 1}\nsecond: *shared\n");
        let [anchor, alias] = tree.events() else {
            panic!("expected an anchor and an alias, found {:?}", tree.events());
        };
        assert_eq!(
            anchor.kind(),
            &EventKind::Anchor {
                name: "shared".into()
            }
        );
        assert_eq!(lines(anchor.span()), (1, 8, 1, 15));
        assert_eq!(
            alias.kind(),
            &EventKind::Alias {
                name: "shared".into(),
                anchor: anchor.span()
            }
        );
        assert_eq!(lines(alias.span()), (2, 9, 2, 16));
        assert_eq!(alias.span().bytes(), 30..37);
        let value = second_value(root(&tree));
        assert_eq!(
            value.content(),
            &Content::Alias("shared".into()),
            "never expanded"
        );
        assert_eq!(value.span(), alias.span());
    }

    #[test]
    fn events_are_located_where_they_are_written() {
        struct Case {
            name: &'static str,
            text: &'static str,
            want: &'static [(&'static str, Lines)],
        }
        let cases = [
            Case {
                name: "plain YAML has no event",
                text: "a: [1, {b: c}]\nd: 'e'\n",
                want: &[],
            },
            Case {
                name: "keys compare by text, whatever their style",
                text: "a: 1\n'a': 2\n",
                want: &[("duplicate a, first at (1, 1, 1, 2)", (2, 1, 2, 4))],
            },
            Case {
                name: "a core tag",
                text: "a: !!str 1\n",
                want: &[("tag tag:yaml.org,2002:str", (1, 4, 1, 9))],
            },
            Case {
                name: "a verbatim tag may hold a comma",
                text: "a: !<tag:x,y> 1\n",
                want: &[("tag tag:x,y", (1, 4, 1, 14))],
            },
            Case {
                name: "an anchor and a tag on a block mapping",
                text: "top: &a !t\n  k: v\n",
                want: &[("anchor a", (1, 6, 1, 8)), ("tag !t", (1, 9, 1, 11))],
            },
            Case {
                name: "a merge key",
                text: "<<: {a: 1}\n",
                want: &[("merge key", (1, 1, 1, 3))],
            },
            Case {
                name: "a quoted << is no merge key",
                text: "'<<': 1\n",
                want: &[],
            },
            Case {
                name: "a second document, where it begins",
                text: "a: 1\n---\nb: 2\n",
                want: &[("extra document", (2, 1, 2, 1))],
            },
        ];
        for case in cases {
            let tree = parsed(case.text);
            let got: Vec<(String, Lines)> = tree
                .events()
                .iter()
                .map(|event| (label(event.kind()), lines(event.span())))
                .collect();
            let want: Vec<(String, Lines)> = case
                .want
                .iter()
                .map(|(label, at)| ((*label).to_owned(), *at))
                .collect();
            assert_eq!(got, want, "case: {}", case.name);
        }
    }

    #[test]
    fn spans_follow_the_verdict_convention() {
        struct Case {
            name: &'static str,
            text: &'static str,
            node: fn(&Node) -> &Node,
            bytes: std::ops::Range<usize>,
            want: Lines,
        }
        let cases = [
            Case {
                name: "a plain scalar",
                text: "key: value\n",
                node: first_value,
                bytes: 5..10,
                want: (1, 6, 1, 11),
            },
            Case {
                name: "columns count scalar values, offsets bytes",
                text: "é: ü\n",
                node: first_value,
                bytes: 4..6,
                want: (1, 4, 1, 5),
            },
            Case {
                name: "a quoted scalar spans its quotes",
                text: "a: \"xy\"\n",
                node: first_value,
                bytes: 3..7,
                want: (1, 4, 1, 8),
            },
            Case {
                name: "a block scalar ends after its last character",
                text: "a: |\n  x\n\nb: 1\n",
                node: first_value,
                bytes: 3..8,
                want: (1, 4, 2, 4),
            },
            Case {
                name: "an empty value covers no character",
                text: "a:\nb: 1\n",
                node: first_value,
                bytes: 1..1,
                want: (1, 2, 1, 2),
            },
            Case {
                name: "a block mapping ends with its last node",
                text: "a:\n  b: 1\nc: 2\n",
                node: first_value,
                bytes: 5..9,
                want: (2, 3, 2, 7),
            },
            Case {
                name: "a flow mapping ends after its brace",
                text: "a: {b: 1}\n",
                node: first_value,
                bytes: 3..9,
                want: (1, 4, 1, 10),
            },
            Case {
                name: "CR LF ends one line",
                text: "a: 1\r\nb: 2\r\n",
                node: second_value,
                bytes: 9..10,
                want: (2, 4, 2, 5),
            },
            Case {
                name: "a byte-order mark takes no column",
                text: "\u{feff}a: 1\n",
                node: first_key,
                bytes: 3..4,
                want: (1, 1, 1, 2),
            },
            Case {
                name: "a tagged node starts at its tag",
                text: "a: !t x\n",
                node: first_value,
                bytes: 3..7,
                want: (1, 4, 1, 8),
            },
        ];
        for case in cases {
            let tree = parsed(case.text);
            let span = (case.node)(root(&tree)).span();
            assert_eq!(span.bytes(), case.bytes, "bytes, case: {}", case.name);
            assert_eq!(lines(span), case.want, "lines, case: {}", case.name);
        }
    }

    #[test]
    fn only_the_first_document_is_the_root() {
        let tree = parsed("a: 1\n---\nb: 2\n");
        let key = first_key(root(&tree));
        assert_eq!(
            key.content(),
            &Content::Scalar(Scalar::new("a".into(), ScalarStyle::Plain))
        );
        assert_eq!(entries(root(&tree)).len(), 1);
    }

    #[test]
    fn a_text_with_no_document_has_no_root() {
        for text in ["", "# a comment only\n"] {
            let tree = parsed(text);
            assert!(tree.root().is_none(), "case: {text:?}");
            assert!(tree.events().is_empty(), "case: {text:?}");
        }
    }

    #[test]
    fn nesting_past_the_bound_is_an_error_where_it_passes() {
        let deepest = format!("{}x\n", "- ".repeat(MAX_DEPTH));
        assert!(parse(&deepest).is_ok(), "{MAX_DEPTH} levels parse");

        let deeper = format!("{}x\n", "- ".repeat(MAX_DEPTH + 1));
        let error = parse(&deeper).expect_err("one level more is refused");
        let column = 2 * MAX_DEPTH + 1;
        assert_eq!(lines(error.span()), (1, column, 1, column));

        // Far deeper text is refused the same way, and dropping what was
        // built before the refusal does not exhaust the stack.
        let abyss = format!("{}x\n", "- ".repeat(100_000));
        assert!(parse(&abyss).is_err());
    }

    #[test]
    fn malformed_yaml_is_an_error_where_the_parser_stopped() {
        struct Case {
            name: &'static str,
            text: &'static str,
            want: Lines,
        }
        let cases = [
            Case {
                name: "an unclosed flow sequence",
                text: "a: [1, 2\n",
                want: (2, 1, 2, 1),
            },
            Case {
                name: "an alias with no anchor",
                text: "a: *nope\n",
                want: (1, 4, 1, 4),
            },
            Case {
                name: "a key at the wrong indent",
                text: "a: 1\n  b: 2\n",
                want: (2, 4, 2, 4),
            },
        ];
        for case in cases {
            let error = parse(case.text).expect_err(case.name);
            assert_eq!(lines(error.span()), case.want, "case: {}", case.name);
            assert_eq!(
                error.span().start(),
                error.position(),
                "case: {}",
                case.name
            );
            assert!(!error.reason().is_empty(), "case: {}", case.name);
        }
    }
}

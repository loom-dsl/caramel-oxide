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

//! A document: its header, read before its body (R-INTRO-003), and the
//! document-level refusals of R-INTRO-001 and R-INTRO-005.
//!
//! R-INTRO-002 and R-INTRO-004 bind the processor to refuse what R-INTRO-001
//! and R-INTRO-003 refuse in a specification; those refusals cite the
//! specification statements. R-INTRO-004's other refusal, a kind outside what
//! the document's position in a set accepts, needs the set, and is the
//! loading exchange's.

use std::sync::Arc;

use crate::finding::{Finding, NodePath, Statement};
use crate::syntax::{self, Content, EventKind, Node, Position, Span, Tree};

use super::environment::{self, Variables};

use super::application::{self, Application};
use super::dialect::{self, Dialect};
use super::located::Located;
use super::machine::{self, Machine};
use super::parameter::Param;
use super::profile::{self, Profile, Selection};
use super::read::{Fields, Reader, describe, key_text, plain, plain_integer};
use super::rest::{self, RestDefinition};
use super::schema::{self, ChannelSchema};
use super::tool::{self, Declarations};

/// The kinds of the language and the deprecated machine kinds (R-INTRO-003).
const KINDS: [(&str, Kind); 11] = [
    ("application-profile", Kind::ApplicationProfile),
    ("agent-profile", Kind::AgentProfile),
    ("machine", Kind::Machine),
    ("tool-selection", Kind::ToolSelection),
    ("tool-declaration", Kind::ToolDeclaration),
    ("rest-definition", Kind::RestDefinition),
    ("llm-configuration", Kind::LlmConfiguration),
    ("channel-schema", Kind::ChannelSchema),
    ("machine-profile", Kind::MachineProfile),
    ("stage-fragment", Kind::StageFragment),
    ("machine-template", Kind::MachineTemplate),
];

/// The one `schema_version` every kind has.
const SCHEMA_VERSION: u64 = 1;

/// What mapping a document's text yields: the document when its header could
/// be read, and every finding, sorted (srd018-the-verdict R2.6, R3.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mapped {
    document: Option<Document>,
    findings: Vec<Finding>,
    /// The tree of a document that declares parameters, which each use of it
    /// binds and maps anew (see [`super::bind`]).
    source: Option<Node>,
    /// The value of each set variable its text took in, with the reference
    /// as it is written (srd023-the-run R11.4).
    values: Vec<(String, String)>,
}

/// One mapped document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    /// The document's resolved path, which its findings name.
    pub file: String,
    /// Its kind and schema version.
    pub header: Header,
    /// Its body, mapped by kind.
    pub body: Body,
}

/// A document's header (R-INTRO-003).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// The kind the document declares.
    pub kind: Located<Kind>,
    /// The schema version it declares, which is 1.
    pub schema_version: Located<u64>,
}

/// The kinds a document declares under `kind` (R-INTRO-003).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `application-profile`.
    ApplicationProfile,
    /// `agent-profile`.
    AgentProfile,
    /// `machine`.
    Machine,
    /// `tool-selection`.
    ToolSelection,
    /// `tool-declaration`.
    ToolDeclaration,
    /// `rest-definition`.
    RestDefinition,
    /// `llm-configuration`.
    LlmConfiguration,
    /// `channel-schema`.
    ChannelSchema,
    /// `machine-profile`, a deprecated predecessor of `machine`.
    MachineProfile,
    /// `stage-fragment`, a deprecated predecessor of `machine`.
    StageFragment,
    /// `machine-template`, a deprecated predecessor of `machine`.
    MachineTemplate,
}

/// A document's body, by its kind; each mapped body is boxed, so a document
/// of an unmapped kind carries none of their size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// An application-profile.
    Application(Box<Application>),
    /// An agent-profile.
    Profile(Box<Profile>),
    /// A machine, which the agents checked from the set share
    /// (srd018-the-verdict R7.2).
    Machine(Arc<Machine>),
    /// A tool-selection.
    Selection(Box<Selection>),
    /// A tool-declaration: a declaration unit.
    Declarations(Box<Declarations>),
    /// A rest-definition.
    Rest(Box<RestDefinition>),
    /// An llm-configuration: a model dialect.
    Dialect(Box<Dialect>),
    /// A channel-schema.
    ChannelSchema(Box<ChannelSchema>),
    /// A deprecated predecessor of `machine`, whose grammar the retired
    /// statements held and no active statement reads (R-INTRO-003).
    Deprecated,
}

impl Mapped {
    /// Returns the document, or `None` when its text or header was refused.
    #[must_use]
    pub fn document(&self) -> Option<&Document> {
        self.document.as_ref()
    }

    /// Returns every finding, in R3.3's order.
    #[must_use]
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }

    /// Returns the document and the findings.
    #[must_use]
    pub fn into_parts(self) -> (Option<Document>, Vec<Finding>) {
        (self.document, self.findings)
    }

    /// Returns the values of set variables the text took in, giving them up.
    pub(super) fn take_values(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut self.values)
    }

    /// Returns the tree of a document that declares parameters, giving it up.
    pub(super) fn take_source(&mut self) -> Option<Node> {
        self.source.take()
    }
}

impl Body {
    /// Returns the parameters the document declares, which makes it a
    /// template or a declaration fragment.
    pub(crate) fn params(&self) -> &[Located<Param>] {
        match self {
            Self::Machine(machine) => &machine.params,
            Self::Declarations(unit) => &unit.params,
            Self::Rest(rest) => &rest.params,
            _ => &[],
        }
    }

    /// Returns every `$param` reference inside a scalar of the document.
    pub(crate) fn references(&self) -> &[Located<String>] {
        match self {
            Self::Machine(machine) => &machine.references,
            Self::Declarations(unit) => &unit.references,
            Self::Rest(rest) => &rest.references,
            _ => &[],
        }
    }
}

impl Kind {
    /// Returns the kind's name, as a document writes it.
    #[must_use]
    pub fn name(self) -> &'static str {
        KINDS
            .iter()
            .find(|(_, kind)| *kind == self)
            .map_or("", |(name, _)| name)
    }

    /// Reports whether the kind is a deprecated predecessor of `machine`.
    #[must_use]
    pub fn is_deprecated(self) -> bool {
        matches!(
            self,
            Self::MachineProfile | Self::StageFragment | Self::MachineTemplate
        )
    }
}

/// Maps one document's text, read from `file`, into the model.
///
/// Nothing is read but `text`: `file` is the document's resolved path
/// (srd018-the-verdict R1.3), which every finding names. A document whose
/// text is not one YAML document with a mapping at its root, or whose header
/// is refused, yields no document; any other refusal leaves the rest of the
/// document mapped, so later statements can still be checked over it.
#[must_use]
pub fn map(file: &str, text: &str) -> Mapped {
    mapped(file, syntax::parse(text))
}

/// Maps the text read from `file` as [`map`] does, after expanding it in
/// `variables` when it is a tool declaration or a REST definition, so that
/// its findings point into `text` as it is written and quote no variable's
/// value (srd023-the-run R11.4, R11.5).
#[must_use]
pub fn map_in(file: &str, text: &str, variables: &Variables) -> Mapped {
    let expanded = environment::expands(text)
        .then(|| environment::expand(text, variables))
        .flatten();
    let Some(expanded) = expanded else {
        return map(file, text);
    };
    let tree = syntax::parse_replaced(&expanded.text, text, &expanded.replaced);
    let mut mapped = mapped(file, tree);
    mapped.values = expanded.values;
    for finding in &mut mapped.findings {
        finding.quote_as_written(&mapped.values);
    }
    mapped
}

fn mapped(file: &str, tree: Result<syntax::Tree, syntax::SyntaxError>) -> Mapped {
    let mut reader = Reader::new(file);
    let mut source = None;
    let document = match tree {
        Ok(tree) => {
            let document = read_tree(&mut reader, &tree);
            if document
                .as_ref()
                .is_some_and(|d| !d.body.params().is_empty())
            {
                source = tree.root().cloned();
            }
            document
        }
        Err(error) => {
            let message = format!("the text is not YAML: {}", error.reason());
            reader.refuse(
                Statement::Intro001,
                error.span(),
                &NodePath::root(),
                message,
            );
            None
        }
    };
    Mapped {
        document,
        findings: reader.finish(),
        source,
        values: Vec::new(),
    }
}

/// Maps the body of a document of `kind` read from `file`, whose root, with
/// its parameters bound, is `root`.
pub(super) fn map_bound(file: &str, kind: Kind, root: &Node) -> Option<(Body, Vec<Finding>)> {
    let mut reader = Reader::of_bound(file);
    let what = "the root node";
    let fields = reader.fields(root, &NodePath::root(), Statement::Intro001, what)?;
    let body = body(&mut reader, &fields, kind);
    Some((body, reader.finish()))
}

fn read_tree(reader: &mut Reader, tree: &Tree) -> Option<Document> {
    refuse_impurities(reader, tree);
    let Some(root) = tree.root() else {
        let message = "the text holds no YAML document".to_owned();
        let at = Span::point(Position::ORIGIN);
        reader.refuse(Statement::Intro001, at, &NodePath::root(), message);
        return None;
    };
    let Content::Mapping(_) = root.content() else {
        let message = format!(
            "the root node is {}, not a mapping",
            describe(root.content())
        );
        reader.refuse(Statement::Intro001, root.span(), &NodePath::root(), message);
        return None;
    };
    let fields = reader.fields(
        root,
        &NodePath::root(),
        Statement::Intro001,
        "the root node",
    )?;
    let header = header(reader, &fields)?;
    let body = body(reader, &fields, header.kind.value);
    Some(Document {
        file: reader.file().to_owned(),
        header,
        body,
    })
}

/// Maps a document's body by the kind its header declares.
fn body(reader: &mut Reader, fields: &Fields<'_>, kind: Kind) -> Body {
    match kind {
        Kind::ApplicationProfile => Body::Application(Box::new(application::read(reader, fields))),
        Kind::AgentProfile => Body::Profile(Box::new(profile::read(reader, fields))),
        Kind::Machine => Body::Machine(Arc::new(machine::read(reader, fields))),
        Kind::ToolSelection => Body::Selection(Box::new(profile::selection(reader, fields))),
        Kind::ToolDeclaration => Body::Declarations(Box::new(tool::read(reader, fields))),
        Kind::RestDefinition => Body::Rest(Box::new(rest::read(reader, fields))),
        Kind::LlmConfiguration => Body::Dialect(Box::new(dialect::read(reader, fields))),
        Kind::ChannelSchema => {
            Body::ChannelSchema(Box::new(schema::channel_schema(reader, fields)))
        }
        Kind::MachineProfile | Kind::StageFragment | Kind::MachineTemplate => Body::Deprecated,
    }
}

/// Reads `kind` and `schema_version`, both of which every document carries.
fn header(reader: &mut Reader, fields: &Fields<'_>) -> Option<Header> {
    const STATEMENT: Statement = Statement::Intro003;
    let kind = reader
        .required_text(fields, "kind", STATEMENT, "a specification")
        .and_then(|text| {
            let kind = KINDS.iter().find(|(name, _)| *name == text.value);
            if kind.is_none() {
                let names: Vec<&str> = KINDS.iter().map(|(name, _)| *name).collect();
                let message = format!(
                    "`kind` is `{}`, which names no document of the language: {}",
                    text.value,
                    names.join(", ")
                );
                reader.refuse(STATEMENT, text.span, &text.node, message);
            }
            kind.map(|(_, kind)| text.with(*kind))
        });
    let schema_version = schema_version(reader, fields);
    Some(Header {
        kind: kind?,
        schema_version: schema_version?,
    })
}

fn schema_version(reader: &mut Reader, fields: &Fields<'_>) -> Option<Located<u64>> {
    const STATEMENT: Statement = Statement::Intro003;
    let field = reader.require(fields, "schema_version", STATEMENT, "a specification")?;
    let text = reader.text(field.value, &field.path, STATEMENT, "`schema_version`")?;
    if plain(field.value).and_then(plain_integer) == Some(SCHEMA_VERSION) {
        return Some(text.with(SCHEMA_VERSION));
    }
    let message = format!(
        "`schema_version` is `{}`, and it is {SCHEMA_VERSION} for every kind",
        text.value
    );
    reader.refuse(STATEMENT, text.span, &text.node, message);
    None
}

/// Refuses what the syntax component reported beside the tree: a repeated
/// key and a second document, which no single YAML document holds
/// (R-INTRO-001), and every anchor, alias, and merge key (R-INTRO-005). A tag
/// draws no finding, since no statement refuses one.
fn refuse_impurities(reader: &mut Reader, tree: &Tree) {
    for event in tree.events() {
        let (statement, message) = match event.kind() {
            EventKind::DuplicateKey { key, first } => (
                Statement::Intro001,
                format!(
                    "the key `{key}` repeats the key at line {}, column {}; a mapping's keys are unique",
                    first.start().line(),
                    first.start().column()
                ),
            ),
            EventKind::ExtraDocument => (
                Statement::Intro001,
                "a second YAML document begins here, and a specification is one document"
                    .to_owned(),
            ),
            EventKind::Anchor { name } => (
                Statement::Intro005,
                format!("the anchor `&{name}` reuses structure the language does not declare"),
            ),
            EventKind::Alias { name, .. } => (
                Statement::Intro005,
                format!("the alias `*{name}` reuses structure the language does not declare"),
            ),
            EventKind::MergeKey => (
                Statement::Intro005,
                "the merge key `<<` reuses structure the language does not declare".to_owned(),
            ),
            EventKind::Tag { .. } => continue,
        };
        let at = event.span().start();
        let node = tree
            .root()
            .and_then(|root| locate(root, at, &NodePath::root()))
            .unwrap_or_default();
        reader.refuse(statement, event.span(), &node, message);
    }
}

/// Finds the path of the node that starts at `at`; a keyname's path names
/// the value it holds (srd018-the-verdict R2.4).
fn locate(node: &Node, at: Position, path: &NodePath) -> Option<NodePath> {
    let span = node.span();
    if at < span.start() || at > span.end() {
        return None;
    }
    match node.content() {
        Content::Mapping(entries) => {
            for entry in entries {
                let child = path.key(key_text(entry.key()).unwrap_or_default());
                if entry.key().span().start() == at {
                    return Some(child);
                }
                if let Some(found) = locate(entry.value(), at, &child) {
                    return Some(found);
                }
            }
        }
        Content::Sequence(items) => {
            for (index, item) in items.iter().enumerate() {
                if let Some(found) = locate(item, at, &path.index(index)) {
                    return Some(found);
                }
            }
        }
        Content::Scalar(_) | Content::Alias(_) => {}
    }
    (span.start() == at).then(|| path.clone())
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::{MACHINE_HEAD, findings};

    #[test]
    fn a_text_that_is_not_one_yaml_mapping_is_refused_under_r_intro_001() {
        let cases: [(&str, &str, &[&str]); 6] = [
            (
                "an unclosed flow sequence",
                "a: [1\n",
                &["R-INTRO-001 2:1-2:1 /"],
            ),
            ("no document", "", &["R-INTRO-001 1:1-1:1 /"]),
            ("a comment alone", "# c\n", &["R-INTRO-001 1:1-1:1 /"]),
            ("a scalar root", "just text\n", &["R-INTRO-001 1:1-1:10 /"]),
            (
                "a second document",
                "kind: tool-selection\nschema_version: 1\ntools: [a]\n---\nb: 1\n",
                &["R-INTRO-001 4:1-4:1 /"],
            ),
            (
                "a repeated key",
                "kind: tool-selection\nschema_version: 1\ntools: [a]\ntools: [b]\n",
                &["R-INTRO-001 4:1-4:6 /tools"],
            ),
        ];
        for (name, text, want) in cases {
            assert_eq!(findings(text), want, "case: {name}");
        }
    }

    #[test]
    fn the_header_is_refused_under_r_intro_003() {
        let cases: [(&str, &str, &[&str]); 5] = [
            (
                "a kind that is not a scalar",
                "kind: [machine]\nschema_version: 1\n",
                &["R-INTRO-003 1:7-1:16 /kind"],
            ),
            (
                "a quoted version",
                "kind: tool-selection\nschema_version: \"1\"\n",
                &["R-INTRO-003 2:17-2:20 /schema_version"],
            ),
            (
                "no version",
                "kind: tool-selection\n",
                &["R-INTRO-003 1:1-1:21 /"],
            ),
            (
                "a tag draws no finding",
                "kind: !!str tool-selection\nschema_version: 1\ntools: [a]\n",
                &[],
            ),
            (
                "a deprecated kind",
                "kind: stage-fragment\nschema_version: 1\nstage: {}\n",
                &[],
            ),
        ];
        for (name, text, want) in cases {
            assert_eq!(findings(text), want, "case: {name}");
        }
    }

    #[test]
    fn an_alias_is_refused_once_where_it_is_written() {
        let text = format!(
            "{MACHINE_HEAD}budget: &b {{max_iterations: 3}}\non_failure: *b\n\
             transitions: [{{state: A, signal: S, next: B}}]\n"
        );
        assert_eq!(
            findings(&text),
            [
                "R-INTRO-005 8:9-8:11 /budget",
                "R-INTRO-005 9:13-9:15 /on_failure"
            ],
            "no shape finding follows the alias where it stands"
        );
    }
}

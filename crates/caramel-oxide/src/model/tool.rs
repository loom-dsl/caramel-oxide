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

//! The tool-declaration kind: a declaration unit, its imports, its tools, its
//! types, and its fragment expansions (R-TOOL-005, R-TOOL-006, R-TOOL-009,
//! R-TOOL-010, R-MODEL-002, and with [`super::signature`],
//! [`super::contract`], and [`super::schema`] the shape of R-TOOL-001,
//! R-TOOL-002, and R-TOOL-007).
//!
//! Expansion is [`super::expand`]'s.
//!
//! The closure a profile loads is not mapped here: a tool name unique in it,
//! an override with a tool to replace (R-TOOL-005), and phases the machine
//! declares (R-TOOL-010) are the check component's.

use crate::finding::{NodePath, Statement};
use crate::syntax::Node;

use super::contract::{
    CONFIRMATION, Classification, Outcomes, SideEffect, Undo, outcomes, reversibility,
    side_effects, undo,
};
use super::located::{Located, Value};
use super::parameter::{Argument, Param, arguments, params, references};
use super::path::Written;
use super::read::{Fields, Reader, prose_at};
use super::schema::{TypeDecl, types};
use super::signature::{self, Signature};

/// The keynames a tool is read for; every other is kept as written.
const KEYS: [&str; 22] = [
    "name",
    "type",
    "override",
    "visibility",
    "category",
    "description",
    "signature",
    "phases",
    "side_effects",
    "reversibility",
    "undo",
    "init",
    "config",
    "binary",
    "args",
    "argv",
    "precondition",
    "outcomes",
    "dir",
    "stdin_source",
    "stdin_max_bytes",
    "output_cap",
];

/// The builtin whose tool runs a child, a run of another profile, and the field
/// of its `config` that names the profile.
pub(crate) const SELF_INVOKE: &str = "self_invoke";
const CHILD: &str = "profile";

/// The builtin whose tool asks a model, the field of its `config` that names
/// the model dialect, and the one that may name a provider in its place.
pub(crate) const INVOKE_LLM: &str = "invoke_llm";
const DIALECT: &str = "dialect";
const PROVIDER: &str = "provider";

/// The provider whose model dialect a `provider` names, and the path of that
/// dialect in the standard library (srd024-the-tool-kinds R7.1).
const PROVIDER_DIALECTS: [(&str, &str); 1] = [(
    "ollama",
    "/opt/agent-core/tools/providers/ollama/chat-dialect.yaml",
)];

/// The words a tool's `type` takes, absent meaning exec (R-TOOL-006).
const TOOL_TYPES: [(&str, ToolType); 2] =
    [("builtin", ToolType::Builtin), ("exec", ToolType::Exec)];

/// The words a tool's `visibility` takes (R-TOOL-006).
const VISIBILITIES: [(&str, Visibility); 2] = [
    ("external", Visibility::External),
    ("internal", Visibility::Internal),
];

/// A tool-declaration document's body: one declaration unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declarations {
    /// The name the unit gives itself.
    pub unit: Option<Located<String>>,
    /// The parameters a declaration fragment declares.
    pub params: Vec<Located<Param>>,
    /// The units whose tools and types this one reaches.
    pub imports: Vec<Located<Import>>,
    /// The tools the unit declares.
    pub tools: Vec<Located<Tool>>,
    /// The named types the unit declares, in place of tools.
    pub types: Vec<Located<TypeDecl>>,
    /// The fragments the unit expands.
    pub expand: Vec<Located<Expansion>>,
    /// Every `$param(name)` written inside a scalar, by the parameter's name.
    pub references: Vec<Located<String>>,
}

/// An import's path, in one of the two forms R-TOOL-005 admits, or below a
/// package, which no statement gives a form (see [`super::path`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Import {
    /// A path relative to the importing file.
    Relative(String),
    /// A path under a library root, `/opt/<root>/<path>`.
    Library {
        /// The library root's name.
        root: String,
        /// The path below the root.
        path: String,
    },
    /// A path below a package's directory, `<package>:<path>`.
    Package {
        /// The package's name.
        package: String,
        /// The path below its directory.
        path: String,
    },
}

impl Import {
    /// Returns the import as the path forms the loading exchange resolves.
    pub(super) fn written(&self) -> Written {
        match self.clone() {
            Self::Relative(path) => Written::Plain(path),
            Self::Library { root, path } => Written::Library { root, below: path },
            Self::Package { package, path } => Written::Package {
                package,
                below: path,
            },
        }
    }
}

/// One `expand` entry (R-MODEL-002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expansion {
    /// The fragment the entry expands.
    pub fragment: Located<String>,
    /// The values it binds the fragment's parameters to.
    pub args: Vec<Argument>,
    /// The prefix the expanded names take, written under `as`.
    pub prefix: Option<Located<String>>,
}

/// One tool (R-TOOL-006).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tool {
    /// The tool's name.
    pub name: Located<String>,
    /// What the tool is and what runs it, or `None` when its `type` is refused.
    pub kind: Option<ToolKind>,
    /// Whether the tool replaces the tool of its name an import brought in.
    pub replaces: Option<Located<bool>>,
    /// Who may choose the tool; external when absent.
    pub visibility: Option<Located<Visibility>>,
    /// The tool's class for contract validation, as written.
    pub category: Option<Located<String>>,
    /// Prose about the tool.
    pub description: Option<Located<String>>,
    /// The tool's typed messages.
    pub signature: Option<Located<Signature>>,
    /// The states in which a model may choose the tool.
    pub phases: Vec<Located<String>>,
    /// The effects the tool has.
    pub side_effects: Vec<Located<SideEffect>>,
    /// How the tool's effects can be reversed.
    pub reversibility: Option<Located<Classification>>,
    /// Whether the tool runs only once confirmed.
    pub requires_confirmation: Option<Located<Value>>,
    /// How the engine reverses the tool.
    pub undo: Option<Located<Undo>>,
    /// Every other keyname the tool carries, such as `errors` and `metrics`,
    /// as written.
    pub other: Vec<(Located<String>, Located<Value>)>,
}

/// What a tool is, by its `type`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolKind {
    /// A tool the engine builds from one of its factories.
    Builtin(Box<Builtin>),
    /// A tool that runs a program.
    Exec(Box<Exec>),
}

/// A builtin tool's fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Builtin {
    /// The engine factory that builds the tool.
    pub init: Option<Located<String>>,
    /// The configuration the factory decodes, as written.
    pub config: Option<Located<Value>>,
    /// The most lines of its output that a model is sent, as written.
    pub output_cap: Option<Located<Value>>,
}

impl Tool {
    /// Says whether a model may choose the tool, which it may when the tool
    /// does not say (R-TOOL-006).
    #[must_use]
    pub fn is_external(&self) -> bool {
        let visibility = self.visibility.as_ref().map(|at| at.value);
        visibility != Some(Visibility::Internal)
    }

    /// Returns the most lines of the tool's output that a model is sent, as
    /// written. No statement gives the field a form.
    pub(crate) fn output_cap(&self) -> Option<&Located<Value>> {
        match self.kind.as_ref()? {
            ToolKind::Builtin(builtin) => builtin.output_cap.as_ref(),
            ToolKind::Exec(exec) => exec.output_cap.as_ref(),
        }
    }
}

impl Builtin {
    /// Returns the path of the profile the tool runs a child of, as written,
    /// when it is such a tool and names one.
    pub(crate) fn child(&self) -> Option<&Located<Value>> {
        let init = self.init.as_ref()?;
        let config = self.config.as_ref()?;
        (init.value == SELF_INVOKE)
            .then(|| config.value.get(CHILD))
            .flatten()
    }

    /// Returns where the tool names the model dialect it asks a model with, and
    /// the path it names, when it is such a tool and names one: its `dialect`
    /// as written, or, without one, the standard library's dialect of the
    /// provider its `provider` names (R-MODEL-007, srd024-the-tool-kinds R7.1).
    pub(crate) fn dialect(&self) -> Option<(&Located<Value>, &str)> {
        let init = self.init.as_ref()?;
        let config = self.config.as_ref()?;
        if init.value != INVOKE_LLM {
            return None;
        }
        if let Some(dialect) = config.value.get(DIALECT) {
            return Some((dialect, dialect.value.text()?));
        }
        let provider = config.value.get(PROVIDER)?;
        let name = provider.value.text()?;
        let (_, path) = PROVIDER_DIALECTS
            .iter()
            .find(|(provider, _)| *provider == name)?;
        Some((provider, path))
    }
}

/// An exec tool's fields (R-TOOL-009). No statement gives `dir`, the `stdin`
/// fields, or `output_cap` a form, so each is kept as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exec {
    /// The program the tool runs.
    pub binary: Option<Located<String>>,
    /// The program's fixed arguments.
    pub args: Vec<Located<String>>,
    /// How input fields map to the command line, as written.
    pub argv: Option<Located<Value>>,
    /// The gate checked before the program runs.
    pub precondition: Option<Located<String>>,
    /// The table that maps exit codes to signals.
    pub outcomes: Option<Located<Outcomes>>,
    /// The directory the program runs in, as written.
    pub dir: Option<Located<Value>>,
    /// What the program reads on standard input, as written.
    pub stdin_source: Option<Located<Value>>,
    /// The most bytes it is given there, as written.
    pub stdin_max_bytes: Option<Located<Value>>,
    /// The most lines of its output that a model is sent, as written.
    pub output_cap: Option<Located<Value>>,
}

/// Who may choose a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    /// A model may choose it under `$tool`.
    External,
    /// Only a transition runs it.
    Internal,
}

/// A tool's `type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToolType {
    Builtin,
    Exec,
}

/// Reads a tool-declaration document's body from its root mapping.
pub(super) fn read(reader: &mut Reader, fields: &Fields<'_>) -> Declarations {
    let references = references(reader, fields.node, &fields.path);
    if fields.has("tools") {
        let why = "a unit carries `types` or `tools`, never both";
        reader.forbid(fields, "types", Statement::Tool002, why);
    }
    Declarations {
        unit: reader.required_text(fields, "unit", Statement::Tool005, "a declaration unit"),
        params: params(reader, fields),
        imports: imports(reader, fields),
        tools: reader.each_at(fields, "tools", Statement::Tool006, tool),
        types: types(reader, fields),
        expand: expansions(reader, fields),
        references,
    }
}

/// Reads `imports`, each relative or under a library root (R-TOOL-005); a REST
/// unit's imports take the same two forms.
pub(super) fn imports(reader: &mut Reader, fields: &Fields<'_>) -> Vec<Located<Import>> {
    let mut imports = Vec::new();
    for path in reader.texts_at(fields, "imports", Statement::Tool005) {
        if let Some(import) = import(&path.value) {
            imports.push(path.with(import));
        } else {
            let message = format!(
                "the import `{}` is an absolute path outside a library root; an import is \
                 relative to its file or under `/opt/<root>/`",
                path.value
            );
            reader.refuse(Statement::Tool005, path.span, &path.node, message);
        }
    }
    imports
}

fn import(path: &str) -> Option<Import> {
    match Written::read(path) {
        Written::Library { root, below } => Some(Import::Library { root, path: below }),
        Written::Package { package, below } => Some(Import::Package {
            package,
            path: below,
        }),
        Written::Plain(path) => (!path.starts_with('/')).then_some(Import::Relative(path)),
    }
}

/// Reads `expand`, each entry naming its fragment (R-MODEL-002), in a
/// declaration unit or a REST unit.
pub(super) fn expansions(reader: &mut Reader, fields: &Fields<'_>) -> Vec<Located<Expansion>> {
    const STATEMENT: Statement = Statement::Model002;
    let what = "an expand entry";
    reader.entries(fields.get("expand"), STATEMENT, what, |reader, entry| {
        let fragment = reader.required_text(entry, "fragment", STATEMENT, what);
        let args = arguments(reader, entry, "args", STATEMENT);
        let prefix = reader.text_at(entry, "as", STATEMENT);
        Some(Expansion {
            fragment: fragment?,
            args,
            prefix,
        })
    })
}

fn tool(reader: &mut Reader, node: &Node, path: &NodePath) -> Option<Located<Tool>> {
    const STATEMENT: Statement = Statement::Tool006;
    let entry = reader.fields(node, path, STATEMENT, "a tool")?;
    let name = reader.required_text(&entry, "name", STATEMENT, "a tool");
    let kind = kind(reader, &entry);
    let reversibility = reversibility(reader, &entry);
    let exec = matches!(kind, Some(ToolKind::Exec(_)));
    let classification = reversibility.as_ref().map(|class| class.value);
    let tool = Tool {
        replaces: reader.boolean_at(&entry, "override", Statement::Tool005),
        visibility: reader.pick_at(&entry, "visibility", STATEMENT, &VISIBILITIES),
        category: reader.text_at(&entry, "category", STATEMENT),
        description: prose_at(&entry, "description"),
        signature: signature::read(reader, &entry),
        phases: reader.texts_at(&entry, "phases", Statement::Tool010),
        side_effects: side_effects(reader, &entry, Statement::Tool007),
        requires_confirmation: confirmation(&entry),
        undo: undo(reader, &entry, classification, exec),
        other: entry.others(&KEYS),
        reversibility,
        kind,
        name: name?,
    };
    Some(reader.located(node, path, tool))
}

/// Reads `requires_confirmation`, which stands beside the classification as
/// in a REST operation, and which no statement gives a tool.
fn confirmation(tool: &Fields<'_>) -> Option<Located<Value>> {
    let reversibility = tool.written_at("reversibility")?;
    reversibility.value.get(CONFIRMATION).cloned()
}

/// Reads what the tool is: a builtin naming its `init`, or an exec tool
/// naming its `binary`.
fn kind(reader: &mut Reader, tool: &Fields<'_>) -> Option<ToolKind> {
    let declared = if tool.has("type") {
        reader
            .pick_at(tool, "type", Statement::Tool006, &TOOL_TYPES)?
            .value
    } else {
        ToolType::Exec
    };
    Some(match declared {
        ToolType::Builtin => ToolKind::Builtin(Box::new(builtin(reader, tool))),
        ToolType::Exec => ToolKind::Exec(Box::new(exec(reader, tool))),
    })
}

fn builtin(reader: &mut Reader, tool: &Fields<'_>) -> Builtin {
    let why = "an outcome table is for an exec tool, which names a binary, and a builtin has none";
    reader.forbid(tool, "outcomes", Statement::Tool009, why);
    Builtin {
        init: reader.required_text(tool, "init", Statement::Tool006, "a builtin tool"),
        config: tool.written_at("config"),
        output_cap: tool.written_at("output_cap"),
    }
}

fn exec(reader: &mut Reader, tool: &Fields<'_>) -> Exec {
    const STATEMENT: Statement = Statement::Tool009;
    Exec {
        binary: reader.required_text(tool, "binary", STATEMENT, "an exec tool"),
        args: reader.texts_at(tool, "args", STATEMENT),
        argv: tool.written_at("argv"),
        precondition: reader.text_at(tool, "precondition", STATEMENT),
        outcomes: outcomes(reader, tool),
        dir: tool.written_at("dir"),
        stdin_source: tool.written_at("stdin_source"),
        stdin_max_bytes: tool.written_at("stdin_max_bytes"),
        output_cap: tool.written_at("output_cap"),
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::{SIGNATURE, TOOLS_HEAD, declarations, findings};
    use super::*;

    #[test]
    fn a_unit_maps_its_imports_and_tools() {
        let text = format!(
            "kind: tool-declaration\nschema_version: 1\nunit: u\nimports: [/opt/demo-lib/lib-tools.yaml, x.yaml]\n\
             tools:\n  - {{name: t, type: builtin, init: f, {SIGNATURE}}}\n"
        );
        let unit = declarations(&text);
        let imports: Vec<&Import> = unit.imports.iter().map(|import| &import.value).collect();
        let library = Import::Library {
            root: "demo-lib".into(),
            path: "lib-tools.yaml".into(),
        };
        assert_eq!(imports, [&library, &Import::Relative("x.yaml".into())]);
        let tool = &unit.tools[0].value;
        let Some(ToolKind::Builtin(builtin)) = &tool.kind else {
            panic!("expected a builtin, found {:?}", tool.kind);
        };
        assert_eq!(
            builtin.init.as_ref().map(|init| init.value.as_str()),
            Some("f")
        );
        let input = tool
            .signature
            .as_ref()
            .and_then(|signature| signature.value.input.as_ref());
        assert_eq!(
            input.map(|input| input.value.to_string()).as_deref(),
            Some("builtin.Message")
        );
    }

    #[test]
    fn tool_shapes_are_refused_where_they_are_written() {
        let outcomes = |rows: &str| {
            format!(
                "{TOOLS_HEAD}  - name: t\n    binary: sh\n    {SIGNATURE}\n    outcomes: [{rows}]\n"
            )
        };
        let cases: [(&str, String, &[&str]); 7] = [
            (
                "an exec tool lacks its binary",
                format!("{TOOLS_HEAD}  - {{name: t, {SIGNATURE}}}\n"),
                &["R-TOOL-009 5:5-5:106 /tools/0"],
            ),
            (
                "an exit code past 255",
                outcomes("{exit: 256, signal: ToolDone}, {default: ToolDone}"),
                &["R-TOOL-009 8:23-8:26 /tools/0/outcomes/0/exit"],
            ),
            (
                "a second default row",
                outcomes("{default: ToolDone}, {default: ToolFailed}"),
                &["R-TOOL-009 8:37-8:58 /tools/0/outcomes/1"],
            ),
            (
                "an import naming only a library root",
                "kind: tool-declaration\nschema_version: 1\nunit: u\nimports: [/opt/lib]\ntools: []\n"
                    .to_owned(),
                &["R-TOOL-005 4:11-4:19 /imports/0"],
            ),
            (
                "an approval of a parameter",
                format!(
                    "{TOOLS_HEAD}  - {{name: t, type: builtin, init: f, signature: \
                     {{input: builtin.Message<builtin.Approved<$T>>, emits: []}}}}\n"
                ),
                &["R-TOOL-001 5:58-5:95 /tools/0/signature/input"],
            ),
            (
                "a tool with no signature",
                format!("{TOOLS_HEAD}  - {{name: t, type: builtin, init: f}}\n"),
                &["R-TOOL-001 5:5-5:38 /tools/0"],
            ),
            (
                "a tool's parameters",
                format!("{TOOLS_HEAD}  - {{name: t, type: builtin, init: f, parameters: {{}}, {SIGNATURE}}}\n"),
                &["R-TOOL-001 5:39-5:49 /tools/0/parameters"],
            ),
        ];
        for (name, text, want) in cases {
            assert_eq!(findings(&text), want, "case: {name}");
        }
    }
}

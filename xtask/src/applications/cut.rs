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

//! Cut copies: the files an agent's set holds, copied into a temporary
//! directory under the same paths below the directory of the checkouts, with
//! one cut made, and both engines' verdicts on each (st046 R2.2). An uncut
//! copy comes first, which says the copy loads as the agent does.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use caramel_oxide::model::Body;
use caramel_oxide::syntax::{Content, Node, parse};

use super::table::{Agent, Cut, Verdict};
use super::{Engines, Loaded, field, items, variables, verdict};

/// The cuts, each with the words the table names it by.
#[derive(Debug, Clone, Copy)]
enum Kind {
    None,
    Template,
    Package,
    Flow,
}

impl Kind {
    fn what(self) -> &'static str {
        match self {
            Self::None => "an uncut copy",
            Self::Template => "a template's state removed",
            Self::Package => "an unknown package",
            Self::Flow => "a broken flow sequence",
        }
    }

    /// Returns the file the cut changes, by its path, and its text cut, when
    /// the agent's set has one to cut.
    fn cut(self, loaded: &Loaded, entry: &str) -> Option<(String, String)> {
        let text = |path: &str| loaded.texts.get(path).map(String::as_str);
        match self {
            Self::None => Some((entry.to_owned(), text(entry)?.to_owned())),
            Self::Template => loaded.set.documents().find_map(|document| {
                let Body::Machine(machine) = &document.body else {
                    return None;
                };
                let entry = machine.compose.first()?;
                let template = loaded.set.target(&entry.value.template)?;
                let cut = without_a_state(text(&template.file)?)?;
                Some((template.file.clone(), cut))
            }),
            Self::Package => {
                let profile = text(entry)?;
                profile.contains("agent-core-tools:").then(|| {
                    (
                        entry.to_owned(),
                        profile.replace("agent-core-tools", "no-such-package"),
                    )
                })
            }
            Self::Flow => loaded.set.documents().find_map(|document| {
                let Body::Declarations(_) = &document.body else {
                    return None;
                };
                let cut = without_a_bracket(text(&document.file)?)?;
                Some((document.file.clone(), cut))
            }),
        }
    }
}

/// Makes the cut copies of the first agent each cut applies to, and takes
/// both engines' verdicts on each.
pub(super) fn copies(
    engines: &Engines,
    agents: &[Agent],
    loads: &[Loaded],
    checkouts: &Path,
) -> Result<Vec<Cut>> {
    let work =
        std::env::temp_dir().join(format!("caramel-oxide-applications-{}", std::process::id()));
    let mut cuts = Vec::new();
    for kind in [Kind::None, Kind::Template, Kind::Package, Kind::Flow] {
        let found = agents.iter().zip(loads).find_map(|(agent, loaded)| {
            let entry = checkouts.join(&agent.application).join(&agent.profile);
            let (file, text) = kind.cut(loaded, &entry.to_string_lossy())?;
            Some((agent, loaded, file, text))
        });
        let Some((agent, loaded, file, text)) = found else {
            let none = Verdict::Refuses("no agent has one".to_owned());
            cuts.push(Cut {
                what: kind.what().to_owned(),
                agent: "-".to_owned(),
                own: none.clone(),
                air: none,
            });
            continue;
        };
        let _ = fs::remove_dir_all(&work);
        fs::create_dir_all(&work).with_context(|| format!("cannot make {}", work.display()))?;
        // The path the engines see, through any link the temporary directory
        // has, so that the prefix comes off what they print.
        let seen = fs::canonicalize(&work).unwrap_or_else(|_| work.clone());
        for (path, text) in &loaded.texts {
            if let Ok(below) = Path::new(path).strip_prefix(checkouts) {
                write(&work.join(below), text)?;
            }
        }
        if let Ok(below) = Path::new(&file).strip_prefix(checkouts) {
            write(&work.join(below), &text)?;
        }
        let root = seen.join(&agent.application);
        let core = seen.join(&agent.core_root);
        let named = variables(loaded.texts.values());
        let run =
            |program: &Path| verdict(program, &root, &agent.profile, &core, &named, false, &seen);
        cuts.push(Cut {
            what: kind.what().to_owned(),
            agent: format!("{} {}", agent.application, agent.profile),
            own: run(&engines.own)?,
            air: run(&engines.air)?,
        });
    }
    let _ = fs::remove_dir_all(&work);
    Ok(cuts)
}

/// Writes `text` at `path`, making its directory.
fn write(path: &Path, text: &str) -> Result<()> {
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)
            .with_context(|| format!("cannot make {}", directory.display()))?;
    }
    fs::write(path, text).with_context(|| format!("cannot write {}", path.display()))
}

/// Returns a machine's text without the second of its states, whole lines
/// cut, when it has more than two.
fn without_a_state(text: &str) -> Option<String> {
    let tree = parse(text).ok()?;
    let states = items(field(tree.root()?, "states")?);
    let [_, second, _, ..] = states else {
        return None;
    };
    let range = second.span().bytes();
    let start = text[..range.start].rfind('\n').map_or(0, |at| at + 1);
    let end = if text[..range.end].ends_with('\n') {
        range.end
    } else {
        text[range.end..]
            .find('\n')
            .map_or(text.len(), |at| range.end + at + 1)
    };
    Some(format!("{}{}", &text[..start], &text[end..]))
}

/// Returns a text without the closing `]` of its first flow sequence, as
/// its tree places it, so that no bracket in a block scalar is taken.
fn without_a_bracket(text: &str) -> Option<String> {
    let tree = parse(text).ok()?;
    let close = flow_end(tree.root()?, text)?;
    Some(format!("{}{}", &text[..close], &text[close + 1..]))
}

/// Returns the offset of the `]` that closes the first flow sequence at or
/// below `node`.
fn flow_end(node: &Node, text: &str) -> Option<usize> {
    let range = node.span().bytes();
    match node.content() {
        Content::Sequence(items) => {
            if text[range.start..].starts_with('[') {
                // The span may run past the `]` to the line's end, so the
                // bracket is the first after the last item.
                let after = items
                    .last()
                    .map_or(range.start + 1, |item| item.span().bytes().end);
                return text[after..].find(']').map(|at| after + at);
            }
            items.iter().find_map(|item| flow_end(item, text))
        }
        Content::Mapping(entries) => entries
            .iter()
            .find_map(|entry| flow_end(entry.value(), text)),
        Content::Scalar(_) | Content::Alias(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_removes_one_state_or_one_bracket() {
        let machine = "kind: machine\nstates:\n  - name: Idle\n  - name: Work\n    meaning: works\n  - name: Done\ntransitions: []\n";
        assert_eq!(
            without_a_state(machine).as_deref(),
            Some("kind: machine\nstates:\n  - name: Idle\n  - name: Done\ntransitions: []\n")
        );
        assert_eq!(without_a_state("states:\n  - name: A\n  - name: B\n"), None);
        let unit =
            "# a [comment]\nkind: tool-declaration\nrun: |\n  [ -n x ]\nargs: [a, b] # [c]\n";
        assert_eq!(
            without_a_bracket(unit).as_deref(),
            Some("# a [comment]\nkind: tool-declaration\nrun: |\n  [ -n x ]\nargs: [a, b # [c]\n")
        );
        assert_eq!(without_a_bracket("a: b\n"), None);
    }
}

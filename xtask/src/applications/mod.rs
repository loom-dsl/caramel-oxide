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

//! `cargo xtask applications`: how caramel-oxide and air-apparent load the
//! applications' agents, side by side (st046-the-loader-reads-the-applications
//! R2.2).
//!
//! For each agent that `agents.tsv` lists, it takes both engines'
//! `--validate-config` verdicts, with every variable the agent's files name
//! unset and then set to a made-up value, names the row of
//! eng08-the-gap-of-the-applications that each first refusal falls under, and
//! sets caramel-oxide's composed machine against `air-apparent --dump-config`
//! by the names of its states and transitions. It then cuts copies of the
//! agents' files in a temporary directory and takes both verdicts on each.
//!
//! A verdict reads files and sends no request (ep008-the-applications-run
//! R1.5). No variable's value is printed: each variable an agent's files name
//! is removed from both engines' environment, or set to the made-up value.

mod cut;
mod table;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use caramel_oxide::model::{Body, DocumentSet, Listed, Loading, Need};
use caramel_oxide::syntax::{Content, Node, parse};

use crate::workspace_root;

use table::{Agent, Measure, Shape, Verdict};

/// The agents, with their applications, core roots, and what they wait for.
const AGENTS: &str = include_str!("agents.tsv");

/// The checkouts that have to be beside caramel-oxide.
const CHECKOUTS: [&str; 4] = [
    "air-apparent",
    "loom-examples",
    "writing-manager",
    "cohere-demo-private",
];

/// The value each variable is set to on the second run.
const MADE_UP: &str = "made-up";

/// The Go engine's program, looked for on the PATH.
const GO_ENGINE: &str = "air-apparent";

/// What `cargo xtask applications` takes.
#[derive(Debug, clap::Args)]
pub struct Options {
    /// The directory that holds caramel-oxide's, air-apparent's, and the three
    /// applications' checkouts [default: the one that holds this workspace].
    #[arg(long, value_name = "DIR")]
    checkouts: Option<PathBuf>,

    /// air-apparent's program [default: air-apparent on the PATH].
    #[arg(long = "air-apparent", value_name = "PROGRAM")]
    air_apparent: Option<PathBuf>,
}

/// Runs the comparison and prints its table; fails where an agent that
/// waits for nothing differs, a refusal of caramel-oxide falls under a row
/// that is built, the composed machines differ, or a cut copy differs.
pub fn applications(options: &Options) -> Result<()> {
    let root = workspace_root();
    let checkouts = match &options.checkouts {
        Some(checkouts) => checkouts.clone(),
        None => root
            .parent()
            .context("the workspace has no directory above it")?
            .to_path_buf(),
    };
    let missing: Vec<&str> = CHECKOUTS
        .into_iter()
        .filter(|name| !checkouts.join(name).is_dir())
        .collect();
    ensure!(
        missing.is_empty(),
        "check out {} beside caramel-oxide, in {}",
        missing.join(", "),
        checkouts.display()
    );
    let air = match &options.air_apparent {
        Some(program) => program.clone(),
        None => {
            on_path(GO_ENGINE).with_context(|| format!("there is no {GO_ENGINE} on the PATH"))?
        }
    };
    let status = Command::new("cargo")
        .current_dir(&root)
        .args([
            "build",
            "--quiet",
            "--package",
            "caramel-oxide-cli",
            "--bin",
            "caramel-oxide",
        ])
        .status()
        .context("cannot run cargo")?;
    ensure!(status.success(), "cargo cannot build caramel-oxide");
    let own = root.join("target/debug/caramel-oxide");
    let engines = Engines { own, air };
    println!("{}", engines.versions(&checkouts));
    let agents = table::agents(AGENTS)?;
    let mut measures = Vec::new();
    let mut loads = Vec::new();
    for agent in &agents {
        let (measure, loaded) = engines.measure(agent, &checkouts)?;
        println!("{}", measure.line());
        measures.push(measure);
        loads.push(loaded);
    }
    let cuts = cut::copies(&engines, &agents, &loads, &checkouts)?;
    print!("{}", table::render(&measures, &cuts));
    let failures = table::failures(&measures, &cuts);
    if !failures.is_empty() {
        bail!("{}", failures.join("\n"));
    }
    Ok(())
}

/// The two programs whose verdicts are compared.
struct Engines {
    own: PathBuf,
    air: PathBuf,
}

/// An agent's files as caramel-oxide's loader gathered them.
struct Loaded {
    set: DocumentSet,
    /// Each file read, by its path, with its text.
    texts: BTreeMap<String, String>,
}

impl Engines {
    /// The engines' versions and the commits of the checkouts, which the
    /// record of a table names (ep008 R1.5).
    fn versions(&self, checkouts: &Path) -> String {
        let version = |program: &Path| {
            let output = Command::new(program).arg("--version").output();
            let text =
                output.map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned());
            text.unwrap_or_default()
        };
        let mut lines = vec![
            format!("caramel-oxide: {}", version(&self.own)),
            format!("air-apparent: {}", version(&self.air)),
        ];
        for name in CHECKOUTS {
            let output = Command::new("git")
                .current_dir(checkouts.join(name))
                .args(["rev-parse", "--short=12", "HEAD"])
                .output();
            let commit =
                output.map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned());
            lines.push(format!("{name}: {}", commit.unwrap_or_default()));
        }
        lines.join("\n")
    }

    /// Takes both engines' verdicts on `agent`, and its composed machines.
    fn measure(&self, agent: &Agent, checkouts: &Path) -> Result<(Measure, Loaded)> {
        let root = checkouts.join(&agent.application);
        let core = checkouts.join(&agent.core_root);
        let loaded = load(&root.join(&agent.profile), &core, &root);
        let variables = variables(loaded.texts.values());
        let deprecated = loaded
            .texts
            .values()
            .any(|text| text.contains("kind: machine-profile"));
        let run = |program: &Path, made_up: bool| {
            verdict(
                program,
                &root,
                &agent.profile,
                &core,
                &variables,
                made_up,
                checkouts,
            )
        };
        let own = [run(&self.own, false)?, run(&self.own, true)?];
        let air = [run(&self.air, false)?, run(&self.air, true)?];
        let machines = match (&own[0], &air[0]) {
            (Verdict::Accepts, Verdict::Accepts) => {
                let ours = composed(&loaded, &root.join(&agent.profile));
                let theirs = self.dump(&root, &agent.profile, &core, &variables)?;
                Some(ours.is_some() && ours == theirs)
            }
            _ => None,
        };
        let measure = Measure {
            agent: agent.clone(),
            variables: variables.len(),
            deprecated,
            own,
            air,
            machines,
        };
        Ok((measure, loaded))
    }

    /// Returns the machine `air-apparent --dump-config` composes.
    fn dump(
        &self,
        root: &Path,
        profile: &str,
        core: &Path,
        variables: &BTreeSet<String>,
    ) -> Result<Option<Shape>> {
        let mut command = Command::new(&self.air);
        command
            .current_dir(root)
            .args(["--dump-config", "--profile", profile, "--core-root"])
            .arg(core);
        for name in variables {
            command.env_remove(name);
        }
        let output = command.output().context("cannot run air-apparent")?;
        Ok(dumped(&String::from_utf8_lossy(&output.stdout)))
    }
}

/// Runs `program --validate-config` on `profile` from `root`, with each
/// variable removed from its environment or set to the made-up value.
fn verdict(
    program: &Path,
    root: &Path,
    profile: &str,
    core: &Path,
    variables: &BTreeSet<String>,
    made_up: bool,
    checkouts: &Path,
) -> Result<Verdict> {
    let mut command = Command::new(program);
    command
        .current_dir(root)
        .args(["--validate-config", "--profile", profile, "--core-root"])
        .arg(core);
    for name in variables {
        if made_up {
            command.env(name, MADE_UP);
        } else {
            command.env_remove(name);
        }
    }
    let output = command
        .output()
        .with_context(|| format!("cannot run {}", program.display()))?;
    if output.status.success() {
        return Ok(Verdict::Accepts);
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let prefix = format!("{}/", checkouts.display());
    Ok(Verdict::Refuses(
        table::first_refusal(&stderr).replace(&prefix, ""),
    ))
}

/// Gathers the set the profile at `entry` reaches, from the file system, as
/// the command does, with no variable handed in.
fn load(entry: &Path, core: &Path, working: &Path) -> Loaded {
    let mut loading = Loading::new();
    loading.core_root(&core.to_string_lossy());
    loading.working_directory(&working.to_string_lossy());
    loading.name_file(&entry.to_string_lossy());
    let mut texts = BTreeMap::new();
    while let Some(need) = loading.next_need() {
        match need {
            Need::Read(path) => {
                let text = fs::read_to_string(&path).ok();
                loading.read(&path, text.as_deref());
                texts.extend(text.map(|text| (path, text)));
            }
            Need::List(path) => {
                let entries = fs::read_dir(&path).ok().map(|entries| {
                    let mut listed: Vec<Listed> = entries
                        .flatten()
                        .map(|entry| Listed {
                            name: entry.file_name().to_string_lossy().into_owned(),
                            directory: entry.file_type().is_ok_and(|kind| kind.is_dir()),
                        })
                        .collect();
                    listed.sort_by(|a, b| a.name.cmp(&b.name));
                    listed
                });
                loading.list(&path, entries.as_deref());
            }
        }
    }
    Loaded {
        set: loading.finish(),
        texts,
    }
}

/// Returns the names of the variables that `${NAME}` and `${NAME:-default}`
/// name in `texts` (srd023-the-run R11.1).
fn variables<'t>(texts: impl IntoIterator<Item = &'t String>) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for text in texts {
        for (_, after) in text
            .match_indices("${")
            .map(|(at, _)| text.split_at(at + 2))
        {
            let name: String = after
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            let rest = &after[name.len()..];
            let first = name.chars().next();
            if first.is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                && (rest.starts_with('}') || rest.starts_with(":-"))
            {
                names.insert(name);
            }
        }
    }
    names
}

/// Returns the machine caramel-oxide composes for the profile at `entry`, by
/// the names of its states and transitions.
fn composed(loaded: &Loaded, entry: &Path) -> Option<Shape> {
    let profile = loaded.set.document(&entry.to_string_lossy())?;
    let Body::Profile(profile) = &profile.body else {
        return None;
    };
    let machine = loaded.set.target(profile.machine.as_ref()?)?;
    let Body::Machine(machine) = &loaded.set.assembled(machine).body else {
        return None;
    };
    let states = machine
        .states
        .iter()
        .map(|state| state.value.name.value.clone());
    let transitions = machine.transitions.iter().map(|transition| {
        let transition = &transition.value;
        Shape::transition(
            &transition.state.value,
            &transition.signal.value,
            &transition.next.value,
        )
    });
    Some(Shape {
        states: states.collect(),
        transitions: transitions.collect(),
    })
}

/// Reads the machine of `air-apparent --dump-config`'s text.
fn dumped(text: &str) -> Option<Shape> {
    let tree = parse(text).ok()?;
    let machine = field(tree.root()?, "machine")?;
    let states = items(field(machine, "states")?)
        .iter()
        .filter_map(|state| field(state, "name").and_then(scalar))
        .collect();
    let transitions = items(field(machine, "transitions")?)
        .iter()
        .filter_map(|transition| {
            let part = |name| field(transition, name).and_then(scalar);
            Some(Shape::transition(
                &part("state")?,
                &part("signal")?,
                &part("next")?,
            ))
        })
        .collect();
    Some(Shape {
        states,
        transitions,
    })
}

/// Returns the value of the mapping `node`'s key `name`.
fn field<'n>(node: &'n Node, name: &str) -> Option<&'n Node> {
    let Content::Mapping(entries) = node.content() else {
        return None;
    };
    let entry = entries
        .iter()
        .find(|entry| scalar(entry.key()).as_deref() == Some(name))?;
    Some(entry.value())
}

/// Returns a sequence's items, or none.
fn items(node: &Node) -> &[Node] {
    match node.content() {
        Content::Sequence(items) => items,
        _ => &[],
    }
}

/// Returns a scalar node's text.
fn scalar(node: &Node) -> Option<String> {
    match node.content() {
        Content::Scalar(scalar) => Some(scalar.text().to_owned()),
        _ => None,
    }
}

/// Returns the path of `program` in a directory of the PATH.
fn on_path(program: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    env::split_paths(&path)
        .map(|directory| directory.join(program))
        .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_variables_of_the_texts_are_the_names_that_expand() {
        let texts = [
            "a: ${HOST:-127.0.0.1}:${PORT}\nb: $PLAIN ${1:-x} ${x#y} ${ N } ${_U:-}".to_owned(),
            "c: ${HOST}".to_owned(),
        ];
        let names: Vec<String> = variables(&texts).into_iter().collect();
        assert_eq!(names, ["HOST", "PORT", "_U"]);
    }

    #[test]
    fn a_dump_gives_its_machine_by_names() {
        let text = "dump_version: 1\nprofile: {name: p}\nmachine:\n  name: m\n  states:\n    - name: Idle\n    - name: Done\n      run_status: succeeded\n  transitions:\n    - state: Idle\n      signal: Seed\n      next: Done\n";
        let shape = dumped(text).expect("a machine");
        assert_eq!(shape.states.iter().collect::<Vec<_>>(), ["Done", "Idle"]);
        assert_eq!(
            shape.transitions.iter().collect::<Vec<_>>(),
            ["Idle -Seed-> Done"]
        );
        assert_eq!(dumped("profile: {}"), None);
    }
}

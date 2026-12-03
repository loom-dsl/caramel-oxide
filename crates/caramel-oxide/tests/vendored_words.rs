// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The checker over every word this repository runs (st021 R1.4): each
//! agent-profile of the sdlc-manager release vendored under .sdlc-manager.
//!
//! Each profile is the one entry of its own declaration set, as `caramel check
//! --core-root .sdlc-manager/agent-core <profile>` loads it. The findings that
//! stand are listed here, each with the issue that settles it: a finding the
//! list lacks fails the test, and so does a listed one no profile draws any
//! more, which a later release of sdlc-manager mended.
//!
//! A profile that draws no finding yields the agent an engine runs, and no
//! parameter reference is left in it. The engine builds every tool of such an
//! agent, so nothing it refuses on its own stands in a word
//! (srd024-the-tool-kinds). It takes the whole agent too, unless that runs a
//! builtin it does not have, and the children it starts, unless the checker or
//! the engine refuses one of them as a word of its own.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use caramel_oxide::check::{self, Agent, Checked};
use caramel_oxide::engine::child::{ChildError, ChildTool, check_children};
use caramel_oxide::engine::compose::Compose;
use caramel_oxide::engine::exec::ExecTool;
use caramel_oxide::engine::json;
use caramel_oxide::engine::predicate::Predicate;
use caramel_oxide::engine::rest::RestTool;
use caramel_oxide::engine::{Engine, EngineError};
use caramel_oxide::model::{Action, Builtin, DocumentSet, Listed, Loading, Need, ToolKind};

/// The repository's root, which every path here is relative to.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// Where the vendored release keeps a directory for each word.
const WORDS: &str = ".sdlc-manager/agents";

/// The standard library the release was vendored with.
const CORE: &str = ".sdlc-manager/agent-core";

/// How many words the release has, so a listing that finds none is no pass.
const COUNT: usize = 88;

/// The builtins that only words with a model run, or words that srd024's
/// non-goals leave to a command: `done` and `format_report`, and
/// `read_resource`.
const OTHER_BUILTINS: [&str; 3] = ["done", "format_report", "read_resource"];

/// The one tool of a word that starts no child: its `seed` has no parameters.
/// agent-kernel v0.20261203.0 refuses a run with such a tool as well.
const NO_PARAMETERS: (&str, &str, &str) = (
    ".sdlc-manager/agents/tasks/profile.yaml",
    "backlog_components",
    "config field \"seed.parameters\" is missing, empty, or of another type",
);

/// What begins a parameter reference (R-MACH-008).
const REFERENCE: &str = "$param(";

/// The templates of .sdlc-manager/units that lack a `name`.
const UNNAMED: [&str; 19] = [
    "add-worktree",
    "claim",
    "doctor",
    "install-apply",
    "install-plan",
    "install-skills",
    "merge-branch",
    "merge-gate",
    "open-branch",
    "people",
    "plan-candidates",
    "plan-events",
    "plan-milestone",
    "plan-sprint-ends",
    "plan-sprint-issue",
    "release-facts",
    "release-gate",
    "release-next",
    "release-tag",
];

/// The issue each unnamed template's finding belongs to.
const UNNAMED_ISSUE: &str = "mesh-intelligence/sdlc-manager#420";

/// Every other finding that stands: its statement, file under .sdlc-manager,
/// and node path, and the issue it belongs to.
const STANDING: [(&str, &str, &str, &str); 4] = [
    (
        "R-MODEL-005",
        "agents/release/machine.yaml",
        "/compose/2",
        "mesh-intelligence/sdlc-manager#421",
    ),
    (
        "R-MODEL-005",
        "agents/release-gate/machine.yaml",
        "/compose/1",
        "mesh-intelligence/sdlc-manager#421",
    ),
    (
        "R-TOOL-001",
        "units/plan-write.yaml",
        "/tools/2/signature/emits/0/message",
        "mesh-intelligence/sdlc-manager#422",
    ),
    (
        "R-TOOL-001",
        "units/plan-write.yaml",
        "/tools/2/signature/emits/1/message",
        "mesh-intelligence/sdlc-manager#422",
    ),
];

#[test]
fn every_vendored_word_draws_the_findings_that_stand_and_no_other() {
    let mut standing = standing();
    let mut problems = Vec::new();
    for profile in profiles() {
        let Err(refusal) = check::check(load(&profile)) else {
            continue;
        };
        for reference in refusal.unresolved() {
            let problem = format!(
                "{profile}: {} {} is unresolved: {:?}",
                reference.from, reference.node, reference.target
            );
            problems.push(problem);
        }
        for path in refusal.unreadable() {
            problems.push(format!("{profile}: {path} cannot be read"));
        }
        for finding in refusal.findings() {
            let key = (
                finding.statement().to_string(),
                finding.file().to_owned(),
                finding.node().to_string(),
            );
            let message = finding.message();
            match standing.get_mut(&key) {
                Some((_, drawn)) => *drawn = true,
                None => problems.push(format!("{profile}: no issue holds {key:?}: {message}")),
            }
        }
    }
    let gone = standing.iter().filter(|(_, (_, drawn))| !drawn);
    problems.extend(gone.map(|(key, (issue, _))| format!("no word draws {key:?} of {issue}")));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_word_that_passes_yields_the_agent_an_engine_runs() {
    let mut passed = 0;
    for profile in profiles() {
        let Ok(set) = check::check(load(&profile)) else {
            continue;
        };
        passed += 1;
        let Some(agent) = set.agent(&profile) else {
            panic!("{profile}: a checked profile has no agent");
        };
        assert_whole(&profile, &agent);
    }
    assert!(passed > 0, "some word passes");
}

#[test]
fn the_engine_builds_the_tools_of_every_word_that_passes() {
    let mut built: BTreeMap<&str, usize> = BTreeMap::new();
    let mut problems = Vec::new();
    let mut drawn = false;
    for profile in profiles() {
        let Ok(set) = check::check(load(&profile)) else {
            continue;
        };
        let agent = set.agent(&profile).expect("a checked profile has an agent");
        let agent = agent.get();
        for (name, tool) in &agent.tools {
            let tool = &tool.value;
            let (kind, fault) = match &tool.kind {
                Some(ToolKind::Exec(exec)) => {
                    let made = ExecTool::new(tool, exec, &agent.types);
                    ("exec", made.err().map(|error| error.to_string()))
                }
                Some(ToolKind::Builtin(builtin)) => match builtin_fault(name, builtin, agent) {
                    Some(made) => made,
                    None => continue,
                },
                None => panic!("{profile}: {name} has no kind"),
            };
            *built.entry(kind).or_default() += 1;
            let Some(fault) = fault else {
                continue;
            };
            if (&*profile, &**name, &*fault) == NO_PARAMETERS {
                drawn = true;
            } else {
                problems.push(format!("{profile}: {name}: {fault}"));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(drawn, "no word draws {NO_PARAMETERS:?}");
    let kinds: Vec<&str> = built.into_keys().collect();
    assert_eq!(
        kinds,
        [
            "compose",
            "exec",
            "rest_client_invoke",
            "self_invoke",
            "value_predicate"
        ]
    );
}

#[test]
fn the_engine_takes_every_word_that_passes_and_runs_the_builtins_it_has() {
    let mut taken = 0;
    for profile in profiles() {
        let Ok(set) = check::check(load(&profile)) else {
            continue;
        };
        let agent = set.agent(&profile).expect("a checked profile has an agent");
        match Engine::new(agent, None) {
            Ok(_) => taken += 1,
            Err(EngineError::Builtin { init, .. }) if OTHER_BUILTINS.contains(&init.as_str()) => {}
            Err(EngineError::Child { tool, error })
                if (&*profile, &*tool, &*error.to_string()) == NO_PARAMETERS => {}
            Err(error) => panic!("{profile}: {error}"),
        }
    }
    assert!(taken > 0, "some word is taken");
}

#[test]
fn the_children_of_a_word_are_words_and_refuse_it_only_when_refused_themselves() {
    let (mut whole, mut children) = (0, 0);
    for profile in profiles() {
        let Some(engine) = engine(&profile) else {
            continue;
        };
        let words = profiles();
        for child in engine.children() {
            assert!(words.iter().any(|word| word == child), "{profile}: {child}");
            children += 1;
        }
        let mut refused = None;
        let checked = check_children(&profile, &engine, |child| {
            let agent = check::check(load(child)).ok();
            let agent = agent.and_then(|set| set.agent(child));
            agent.ok_or_else(|| refused = Some(child.to_owned()))
        });
        match checked {
            Ok(()) => whole += 1,
            Err(ChildError::Profile { profile: child, .. }) => assert_eq!(refused, Some(child)),
            Err(ChildError::Engine { profile: child, .. }) => {
                assert!(self::engine(&child).is_none(), "{profile}: {child}");
            }
            Err(error) => panic!("{profile}: {error}"),
        }
    }
    assert!(whole > 0 && children > 0, "some word starts a child");
}

/// Returns the engine of a word that the checker and the engine take.
fn engine(profile: &str) -> Option<Engine> {
    let agent = check::check(load(profile)).ok()?.agent(profile)?;
    Engine::new(agent, None).ok()
}

/// Returns the kind of a builtin tool that the engine has, and what it refuses in
/// the tool's config, or `None` for a tool of another kind.
fn builtin_fault(
    name: &str,
    builtin: &Builtin,
    agent: &Agent,
) -> Option<(&'static str, Option<String>)> {
    let config = builtin.config.as_ref().map(|config| &config.value);
    let config = config.map_or(json::Value::Null, json::declared);
    match builtin.init.as_ref()?.value.as_str() {
        "compose" => {
            let made = Compose::new(&config);
            Some(("compose", made.err().map(|error| error.to_string())))
        }
        "value_predicate" => {
            let made = Predicate::new(name, &config);
            Some(("value_predicate", made.err().map(|error| error.to_string())))
        }
        "self_invoke" => {
            let made = ChildTool::new(name, &config, agent.children.get(name));
            Some(("self_invoke", made.err().map(|error| error.to_string())))
        }
        "rest_client_invoke" => {
            let made = RestTool::new(name, &config, &agent.rest);
            Some((
                "rest_client_invoke",
                made.err().map(|error| error.to_string()),
            ))
        }
        _ => None,
    }
}

/// Asserts that an agent's machine runs no tool the agent lacks, composes
/// nothing further, and that nothing in the agent waits for a parameter.
fn assert_whole(profile: &str, agent: &Checked<Agent>) {
    let machine = agent.machine();
    let machine = machine.get();
    assert!(machine.compose.is_empty(), "{profile}: a template is left");
    assert!(!machine.transitions.is_empty(), "{profile}: it has no step");
    for transition in &machine.transitions {
        if let Some(action) = &transition.value.action
            && let Action::Tool(tool) = &action.value
        {
            assert!(
                agent.get().tools.contains_key(tool),
                "{profile}: it lacks {tool}"
            );
        }
    }
    for definition in &agent.get().rest {
        assert!(definition.version.is_some(), "{profile}: no REST version");
        assert!(
            definition.expand.is_empty(),
            "{profile}: a fragment is left"
        );
    }
    let written = format!("{:?}", agent.get());
    assert!(
        !written.contains(REFERENCE),
        "{profile}: a reference is left"
    );
}

/// Returns each finding that stands, by its statement, file, and node path,
/// with its issue and whether a word has drawn it, which none has yet.
fn standing() -> BTreeMap<(String, String, String), (&'static str, bool)> {
    let unnamed = UNNAMED.iter().map(|template| {
        let file = format!("units/{template}-machine.yaml");
        ("R-MACH-001", file, "/", UNNAMED_ISSUE)
    });
    let listed = STANDING
        .iter()
        .map(|(statement, file, node, issue)| (*statement, (*file).to_owned(), *node, *issue));
    unnamed
        .chain(listed)
        .map(|(statement, file, node, issue)| {
            let file = format!(".sdlc-manager/{file}");
            (
                (statement.to_owned(), file, node.to_owned()),
                (issue, false),
            )
        })
        .collect()
}

/// Lists the vendored words' profiles, in order.
fn profiles() -> Vec<String> {
    let words = listing(WORDS).expect("the repository vendors sdlc-manager");
    let profiles: Vec<String> = words
        .iter()
        .map(|word| format!("{WORDS}/{}/profile.yaml", word.name))
        .filter(|profile| on_disk(profile).is_file())
        .collect();
    assert_eq!(profiles.len(), COUNT, "the vendored release has each word");
    profiles
}

/// Gathers the set one profile reaches, every path relative to the
/// repository's root.
fn load(profile: &str) -> DocumentSet {
    let mut loading = Loading::new();
    loading.core_root(CORE);
    loading.name_file(profile);
    while let Some(need) = loading.next_need() {
        match need {
            Need::Read(path) => {
                let text = fs::read_to_string(on_disk(&path)).ok();
                loading.read(&path, text.as_deref());
            }
            Need::List(path) => {
                let entries = listing(&path);
                loading.list(&path, entries.as_deref());
            }
        }
    }
    loading.finish()
}

fn listing(directory: &str) -> Option<Vec<Listed>> {
    let mut entries: Vec<Listed> = fs::read_dir(on_disk(directory))
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| Listed {
            name: entry.file_name().to_string_lossy().into_owned(),
            directory: entry.path().is_dir(),
        })
        .collect();
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Some(entries)
}

fn on_disk(path: &str) -> std::path::PathBuf {
    Path::new(ROOT).join(path)
}

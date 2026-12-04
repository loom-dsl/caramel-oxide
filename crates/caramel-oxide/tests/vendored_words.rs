// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The checker and the engine over every word this repository runs (st021
//! R1.4): each agent-profile of the sdlc-manager release vendored under
//! .sdlc-manager.
//!
//! Each profile is the one entry of its own declaration set, as `caramel check
//! --core-root .sdlc-manager/agent-core <profile>` loads it. The checker passes
//! every word, and each yields the agent an engine runs, with no parameter
//! reference left in it. The engine builds every tool of such an agent of a kind
//! it has, `NO_PARAMETERS` apart, so nothing it refuses on its own stands in a
//! word (srd024-the-tool-kinds). It takes every word without a model whole, and
//! the children that word starts.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use caramel_oxide::check::{self, Agent, Checked};
use caramel_oxide::engine::child::{ChildTool, check_children};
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
const COUNT: usize = 92;

/// The builtin that calls a model, which a word with a model has a tool of.
const MODEL: &str = "invoke_llm";

/// What begins the name of each builtin that reads or changes a file.
const FILE: &str = "file_";

/// The one tool of a word that starts no child: its `seed` has no parameters.
/// agent-kernel v0.20261203.0 refuses a run with such a tool as well.
const NO_PARAMETERS: (&str, &str, &str) = (
    ".sdlc-manager/agents/tasks/profile.yaml",
    "backlog_components",
    "config field \"seed.parameters\" is missing, empty, or of another type",
);

/// What begins a parameter reference (R-MACH-008).
const REFERENCE: &str = "$param(";

#[test]
fn every_vendored_word_passes_the_check() {
    let refused = profiles().into_iter().filter_map(|profile| {
        let refusal = check::check(load(&profile)).err()?;
        Some(format!("{profile}: {refusal:#?}"))
    });
    let refused: Vec<String> = refused.collect();
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}

#[test]
fn every_word_yields_the_agent_an_engine_runs() {
    for profile in profiles() {
        assert_whole(&profile, &checked(&profile));
    }
}

#[test]
fn the_engine_builds_the_tools_of_every_word() {
    let mut built: BTreeMap<&str, usize> = BTreeMap::new();
    let mut problems = Vec::new();
    let mut drawn = false;
    for profile in profiles() {
        let agent = checked(&profile);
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
fn the_engine_takes_every_word_without_a_model_and_its_children() {
    let words = profiles();
    let mut children = 0;
    for profile in &words {
        let agent = checked(profile);
        if has_model(agent.get()) {
            continue;
        }
        let engine = match Engine::new(agent, None) {
            Ok(engine) => engine,
            Err(error) => panic!("{profile}: {error}"),
        };
        for child in engine.children() {
            assert!(words.iter().any(|word| word == child), "{profile}: {child}");
            children += 1;
        }
        if let Err(error) = check_children(profile, &engine, |child| Ok::<_, ()>(checked(child))) {
            panic!("{profile}: {error}");
        }
    }
    assert!(children > 0, "some word starts a child");
}

#[test]
fn the_engine_takes_a_word_with_a_model_but_for_its_file_tools() {
    let mut words = 0;
    for profile in profiles() {
        let agent = checked(&profile);
        if !has_model(agent.get()) {
            continue;
        }
        words += 1;
        match Engine::new(agent, None).err() {
            // The engine has none of them, and the next issue adds them
            // (srd024-the-tool-kinds R10).
            Some(EngineError::Builtin { init, .. }) if init.starts_with(FILE) => {}
            Some(error) if profile == NO_PARAMETERS.0 => {
                let (_, tool, fault) = NO_PARAMETERS;
                assert_eq!(error.to_string(), format!("tool {tool}: {fault}"));
            }
            None => {}
            Some(error) => panic!("{profile}: {error}"),
        }
    }
    assert_eq!(words, 9);
}

/// Returns the agent of a word, which the checker passes.
fn checked(profile: &str) -> Checked<Agent> {
    match check::check(load(profile)) {
        Ok(set) => set.agent(profile).expect("a checked profile has an agent"),
        Err(refusal) => panic!("{profile}: {refusal:#?}"),
    }
}

/// Returns whether a word has a tool that calls a model.
fn has_model(agent: &Agent) -> bool {
    agent.tools.values().any(|tool| match &tool.value.kind {
        Some(ToolKind::Builtin(tool)) => tool.init.as_ref().is_some_and(|init| init.value == MODEL),
        _ => false,
    })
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

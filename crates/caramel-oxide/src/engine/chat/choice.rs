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

//! The tools a model may choose in each state, and the states that the tools on
//! the way to a `$tool` transition have to name (R-MACH-010, R-TOOL-010,
//! srd023-the-run R9.3).

use std::collections::{BTreeMap, BTreeSet};

use crate::check::{Agent, Routes, Types, admits, body};
use crate::model::{Action, Machine, Tool, Transition};

use super::super::program::EngineError;
use super::config;
use super::manifest::Shown;
use super::reply::Known;

/// The external tools of an agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct Choices {
    tools: BTreeMap<String, Choice>,
    /// Whether a transition of the machine is a `$tool` one. Without any, no
    /// state says which tools a model may choose, so that it may choose all.
    bound: bool,
    /// The states of the tools that ask a model which makes native calls.
    native: BTreeSet<String>,
    /// The transitions that enter each state, by their index in the machine,
    /// in order, which [`agree`] reads. Without a `$tool` transition it asks
    /// for none, and none are kept.
    entering: BTreeMap<String, Vec<usize>>,
}

/// An external tool.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Choice {
    /// The states a `$tool` transition leads to in which a model may choose it.
    states: BTreeSet<String>,
    /// The fields its input requires.
    required: Vec<String>,
    shown: Shown,
}

impl Choices {
    /// Reads the external tools of `agent`.
    ///
    /// # Errors
    ///
    /// Returns the tool that a model may choose in no state, or whose input it
    /// cannot be shown. An agent that runs no model may have such a tool.
    pub(in super::super) fn new(agent: &Agent) -> Result<Self, EngineError> {
        let machine = &agent.machine;
        let targets: BTreeSet<&str> = dynamic(machine)
            .map(|step| step.next.value.as_str())
            .collect();
        let bound = !targets.is_empty();
        if !bound && agent.dialects.is_empty() {
            return Ok(Self {
                tools: BTreeMap::new(),
                bound,
                native: BTreeSet::new(),
                entering: BTreeMap::new(),
            });
        }
        let types = Types::of_agent(&agent.types);
        // The check's table of the machine's routes, built once for every
        // tool and state asked of it.
        let table = Routes::new(machine);
        let mut tools = BTreeMap::new();
        for (name, tool) in &agent.tools {
            let tool = &tool.value;
            if !tool.is_external() {
                continue;
            }
            let states = targets.iter().filter(|state| {
                let routes = |signal: &str| table.routes(state, signal);
                admits(tool, state, is_final(machine, state), routes)
            });
            let states: BTreeSet<String> = states.map(|state| (*state).to_owned()).collect();
            if bound && states.is_empty() {
                return Err(EngineError::NoPhase(name.clone()));
            }
            let shown = Shown::new(tool, &agent.types);
            let choice = Choice {
                states,
                required: required(tool, &types),
                shown: shown.ok_or_else(|| EngineError::Unshown(name.clone()))?,
            };
            tools.insert(name.clone(), choice);
        }
        let asking = agent.tools.values();
        Ok(Self {
            tools,
            bound,
            native: asking
                .filter_map(|tool| config::native_state(&tool.value))
                .collect(),
            entering: entering(machine, &table),
        })
    }

    /// Returns the names of the tools a model may choose in `state`.
    pub(in super::super) fn at(&self, state: &str) -> impl Iterator<Item = &str> {
        self.offered(state).map(|(name, _)| name)
    }

    /// Returns the tools of `state` as a model is shown them.
    pub(super) fn shown(&self, state: &str) -> Vec<&Shown> {
        let offered = self.offered(state);
        offered.map(|(_, choice)| &choice.shown).collect()
    }

    /// Says whether a model that is asked in `state` makes native calls.
    pub(super) fn is_native(&self, state: &str) -> bool {
        self.native.contains(state)
    }

    /// Returns every external tool, as a reply in `state` can name it.
    pub(super) fn known(&self, state: &str) -> BTreeMap<String, Known> {
        let tools = self.tools.iter().map(|(name, choice)| {
            let known = Known {
                available: self.offers(choice, state),
                required: choice.required.clone(),
            };
            (name.clone(), known)
        });
        tools.collect()
    }

    fn offered(&self, state: &str) -> impl Iterator<Item = (&str, &Choice)> {
        let tools = self.tools.iter();
        let offered = tools.filter(move |(_, choice)| self.offers(choice, state));
        offered.map(|(name, choice)| (name.as_str(), choice))
    }

    fn offers(&self, choice: &Choice, state: &str) -> bool {
        !self.bound || choice.states.contains(state)
    }
}

/// Holds the state that a tool names to the machine, and that of each tool that
/// leads to a `$tool` transition to the state it leads to: the one whose signal
/// the transition leaves on, and when that reads a reply, the one that asks for
/// it. `named` gives the `manifest_state` of each tool that has one, and none
/// for a tool that neither asks nor reads.
pub(in super::super) fn agree<'a>(
    agent: &Agent,
    choices: &Choices,
    named: impl Fn(&str) -> Option<&'a str>,
) -> Result<(), EngineError> {
    let machine = &agent.machine;
    let is_there = |state: &str| machine.states.iter().any(|at| at.value.name.value == state);
    let states = agent.tools.keys();
    let mut states = states.filter_map(|tool| Some((tool, named(tool)?)));
    if let Some((tool, state)) = states.find(|(_, state)| !is_there(state)) {
        return Err(EngineError::NoState {
            tool: tool.clone(),
            state: state.to_owned(),
        });
    }
    for choosing in dynamic(machine) {
        let target = choosing.next.value.as_str();
        for reads in before(agent, choices, choosing) {
            let Some(state) = named(reads.tool) else {
                continue;
            };
            let asks = before(agent, choices, reads.step);
            let asks = asks.filter_map(|asks| Some((asks.tool, named(asks.tool)?)));
            let disagrees = [(reads.tool, state)].into_iter().chain(asks);
            let mut disagrees = disagrees.filter(|(_, state)| *state != target);
            if let Some((tool, state)) = disagrees.next() {
                return Err(EngineError::ManifestState {
                    tool: tool.to_owned(),
                    state: state.to_owned(),
                    target: target.to_owned(),
                });
            }
        }
    }
    Ok(())
}

/// A transition and the tool it runs.
struct Runs<'a> {
    step: &'a Transition,
    tool: &'a str,
}

/// Returns each transition that runs a tool whose signal `step` leaves on,
/// from the transitions that enter the state `step` leaves.
fn before<'a>(
    agent: &'a Agent,
    choices: &'a Choices,
    step: &'a Transition,
) -> impl Iterator<Item = Runs<'a>> {
    let entering = choices.entering.get(step.state.value.as_str());
    let entering = entering.map_or(&[][..], Vec::as_slice).iter();
    let steps = entering.filter_map(|index| agent.machine.transitions.get(*index));
    steps.map(|at| &at.value).filter_map(move |earlier| {
        let Some(Action::Tool(tool)) = earlier.action.as_ref().map(|action| &action.value) else {
            return None;
        };
        let signature = agent.tools.get(tool)?.value.signature.as_ref()?;
        let mut emits = signature.value.emits.iter();
        let leads = emits.any(|emit| emit.value.signal.value == step.signal.value);
        leads.then_some(Runs {
            step: earlier,
            tool,
        })
    })
}

/// Returns the transitions that enter each state, by their index in the
/// machine, in order: the routes the check reads, turned the other way in one
/// pass.
fn entering(machine: &Machine, routes: &Routes<'_>) -> BTreeMap<String, Vec<usize>> {
    let mut entering: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (_, leaving) in routes.states() {
        for &index in leaving {
            let Some(step) = machine.transitions.get(index) else {
                continue;
            };
            let next = &step.value.next.value;
            match entering.get_mut(next.as_str()) {
                Some(indices) => indices.push(index),
                None => {
                    entering.insert(next.clone(), vec![index]);
                }
            }
        }
    }
    for indices in entering.values_mut() {
        indices.sort_unstable();
    }
    entering
}

/// Returns the machine's `$tool` transitions.
fn dynamic(machine: &Machine) -> impl Iterator<Item = &Transition> {
    let steps = machine.transitions.iter().map(|step| &step.value);
    steps.filter(|step| {
        let action = step.action.as_ref().map(|action| &action.value);
        action == Some(&Action::Chosen)
    })
}

fn is_final(machine: &Machine, state: &str) -> bool {
    machine.terminal_states.iter().any(|at| at.value == state)
}

/// Returns the fields that the input of `tool` requires, as they are declared.
fn required(tool: &Tool, types: &Types<'_>) -> Vec<String> {
    let input = tool
        .signature
        .as_ref()
        .and_then(|at| at.value.input.as_ref());
    let shape = input.and_then(|input| types.named(body(&input.value)?));
    let required = shape.iter().flat_map(|shape| &shape.required);
    required.map(|field| field.value.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::check_texts;

    /// A conversation in two parts, each of whose models chooses with `$tool`,
    /// and every file it reaches.
    const TALK: [(&str, &str); 7] = [
        (
            "profile.yaml",
            include_str!("../../../tests/ft002_the_scripted_run/talk/profile.yaml"),
        ),
        (
            "selection.yaml",
            include_str!("../../../tests/ft002_the_scripted_run/talk/selection.yaml"),
        ),
        (
            "words.yaml",
            include_str!("../../../tests/ft002_the_scripted_run/talk/words.yaml"),
        ),
        (
            "types.yaml",
            include_str!("../../../tests/ft002_the_scripted_run/talk/types.yaml"),
        ),
        (
            "model.yaml",
            include_str!("../../../tests/ft002_the_scripted_run/talk/model.yaml"),
        ),
        (
            "dialect.yaml",
            include_str!("../../../tests/ft002_the_scripted_run/talk/dialect.yaml"),
        ),
        (
            "machine.yaml",
            include_str!("../../../tests/ft002_the_scripted_run/talk/machine.yaml"),
        ),
    ];

    /// Says whether some transition leaves `state` on `signal`, by the search
    /// over every transition that the routes replaced.
    fn scanned_routes(machine: &Machine, state: &str, signal: &str) -> bool {
        let mut steps = machine.transitions.iter().map(|step| &step.value);
        steps.any(|step| step.state.value == state && step.signal.value == signal)
    }

    /// Returns each transition that runs a tool whose signal `step` leaves on,
    /// with the tool, by the search over every transition that the entering
    /// transitions replaced.
    fn scanned_before<'a>(agent: &'a Agent, step: &Transition) -> Vec<(&'a Transition, &'a str)> {
        let steps = agent.machine.transitions.iter().map(|at| &at.value);
        let found = steps.filter_map(|earlier| {
            let Some(Action::Tool(tool)) = earlier.action.as_ref().map(|action| &action.value)
            else {
                return None;
            };
            let signature = agent.tools.get(tool)?.value.signature.as_ref()?;
            let mut emits = signature.value.emits.iter();
            let leads = earlier.next.value == step.state.value
                && emits.any(|emit| emit.value.signal.value == step.signal.value);
            leads.then_some((earlier, tool.as_str()))
        });
        found.collect()
    }

    #[test]
    fn the_choices_of_a_machine_that_chooses_are_those_the_search_gave() {
        let set = match check_texts(&TALK) {
            Ok(set) => set,
            Err(refusal) => panic!("refused: {:#?}", refusal.findings()),
        };
        let Some(agent) = set.agent("profile.yaml") else {
            panic!("the profile has an agent");
        };
        let agent = agent.get();
        let machine = &agent.machine;
        let choices = match Choices::new(agent) {
            Ok(choices) => choices,
            Err(error) => panic!("no choices: {error}"),
        };
        let targets: BTreeSet<&str> = dynamic(machine)
            .map(|step| step.next.value.as_str())
            .collect();
        assert_eq!(targets, BTreeSet::from(["Last", "Work"]));
        for state in &machine.states {
            let state = state.value.name.value.as_str();
            let external = agent
                .tools
                .iter()
                .filter(|(_, tool)| tool.value.is_external());
            let searched = external.filter(|(_, tool)| {
                let routes = |signal: &str| scanned_routes(machine, state, signal);
                targets.contains(state)
                    && admits(&tool.value, state, is_final(machine, state), routes)
            });
            let searched: Vec<&str> = searched.map(|(name, _)| name.as_str()).collect();
            assert_eq!(choices.at(state).collect::<Vec<_>>(), searched, "{state}");
        }
        let mut found = 0;
        for transition in &machine.transitions {
            let step = &transition.value;
            let read = before(agent, &choices, step).map(|runs| (runs.step, runs.tool));
            let read: Vec<(&Transition, &str)> = read.collect();
            let searched = scanned_before(agent, step);
            assert_eq!(read.len(), searched.len(), "{step:?}");
            for ((read, tool), (searched, want)) in read.into_iter().zip(searched) {
                assert!(std::ptr::eq(read, searched), "{step:?}: {read:?}");
                assert_eq!(tool, want, "{step:?}");
                found += 1;
            }
        }
        assert!(found > 0, "some tool leads to a transition");
    }
}

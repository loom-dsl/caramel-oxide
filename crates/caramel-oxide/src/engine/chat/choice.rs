// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The tools a model may choose in each state, and the states that the tools on
//! the way to a `$tool` transition have to name (R-MACH-010, R-TOOL-010,
//! srd023-the-run R9.3).

use std::collections::{BTreeMap, BTreeSet};

use crate::check::{Agent, Types, admits, body};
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
            });
        }
        let types = Types::of_agent(&agent.types);
        let mut tools = BTreeMap::new();
        for (name, tool) in &agent.tools {
            let tool = &tool.value;
            if !tool.is_external() {
                continue;
            }
            let states = targets.iter().filter(|state| {
                let routes = |signal: &str| routes(machine, state, signal);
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
        for reads in before(agent, choosing) {
            let Some(state) = named(reads.tool) else {
                continue;
            };
            let asks = before(agent, reads.step);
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

/// Returns each transition that runs a tool whose signal `step` leaves on.
fn before<'a>(agent: &'a Agent, step: &'a Transition) -> impl Iterator<Item = Runs<'a>> {
    let steps = agent.machine.transitions.iter().map(|at| &at.value);
    steps.filter_map(|earlier| {
        let Some(Action::Tool(tool)) = earlier.action.as_ref().map(|action| &action.value) else {
            return None;
        };
        let signature = agent.tools.get(tool)?.value.signature.as_ref()?;
        let mut emits = signature.value.emits.iter();
        let leads = earlier.next.value == step.state.value
            && emits.any(|emit| emit.value.signal.value == step.signal.value);
        leads.then_some(Runs {
            step: earlier,
            tool,
        })
    })
}

/// Returns the machine's `$tool` transitions.
fn dynamic(machine: &Machine) -> impl Iterator<Item = &Transition> {
    let steps = machine.transitions.iter().map(|step| &step.value);
    steps.filter(|step| {
        let action = step.action.as_ref().map(|action| &action.value);
        action == Some(&Action::Chosen)
    })
}

fn routes(machine: &Machine, state: &str, signal: &str) -> bool {
    let mut steps = machine.transitions.iter().map(|step| &step.value);
    steps.any(|step| step.state.value == state && step.signal.value == signal)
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

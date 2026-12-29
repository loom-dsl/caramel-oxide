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

//! The loop: from a signal to its transition, the step it runs, and the next
//! signal (srd023-the-run R4 to R6).

use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use std::time::Duration;

use thiserror::Error;

use crate::check::{Agent, Checked};

use super::chat::{self, Chosen, Conversation};
use super::effect::{Effect, EffectId, Outcome, Request};
use super::fan_out::FanOut;
use super::finished::{Finished, LastStep, Note, Status};
use super::go;
use super::json::{self, Value};
use super::log::{Decided, LogStep, StepLog};
use super::message;
use super::program::{Each, EngineError, Program, Route, RouteId, Runs, ToolId};
use super::record::{Entry, Record};
use super::signal::{BUDGET_EXHAUSTED, COMMAND_ERROR, SEED};

/// The names that the steps of a `for_each` have in place of a tool's.
const JOIN: &str = "for_each.join";
const ITEMS: &str = "for_each";
const DISPATCH: &str = "for_each.dispatch";
/// The action of a transition that runs the tool a model chooses, and the name
/// of a step that found none to run.
const CHOSEN: &str = "$tool";

/// The run of a checked agent's machine, as an exchange with a host.
///
/// [`next_step`](Self::next_step) and [`resume`](Self::resume) are the whole of
/// it: the engine gives out an effect, the host performs it and gives back what
/// became of it, until the run has ended. The engine opens, starts, and waits
/// for nothing. A run is stopped by [`cancel`](Self::cancel), and between two
/// calls [`record`](Self::record) and [`notes`](Self::notes) hold all that has
/// happened.
///
/// It is built from a [`Checked<Agent>`], and not from the `Checked<Machine>`
/// that st022-the-engine-loop R1.1 names: a machine runs tools, so its
/// transitions are nothing without them, and both are of one verdict. No other
/// value is accepted, so a machine that was not checked does not run (decision
/// 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Engine {
    program: Program,
    run: Run,
}

/// What the engine needs next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// An effect whose outcome it waits for.
    Effect(Effect),
    /// Nothing: the run has ended.
    Finished(Finished),
}

/// Why an outcome was not taken. The run is as it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ResumeError {
    /// The engine waits for no effect of that id.
    #[error("the engine does not wait for effect {0}")]
    NotWaiting(EffectId),
    /// The outcome is of another kind than the effect.
    #[error("the outcome of effect {0} is of another kind than its request")]
    Kind(EffectId),
}

impl Engine {
    /// Creates the run of `agent`'s machine, with the bytes of its `request`
    /// when it has one (srd023-the-run R1.4). Nothing has happened yet.
    ///
    /// # Errors
    ///
    /// Returns what the engine does not run: a tool whose configuration cannot
    /// be built, a machine without the limits a run needs, or a part of Loom it
    /// does not have. The profile is then refused (srd023-the-run R2.5).
    pub fn new(agent: Checked<Agent>, request: Option<&[u8]>) -> Result<Self, EngineError> {
        let program = Program::new(agent.into_inner())?;
        let run = Run::new(program.initial.clone(), request);
        Ok(Self { program, run })
    }

    /// Returns the paths of the profiles whose children the machine starts, each
    /// once and in order. A host has them checked before it runs the machine
    /// ([`check_children`](super::child::check_children)).
    #[must_use]
    pub fn children(&self) -> BTreeSet<&str> {
        self.program.children()
    }

    /// Goes on until the run needs something, and returns it. While the engine
    /// waits for an outcome, that is the same effect again, and after the end
    /// the same finished run.
    pub fn next_step(&mut self) -> Step {
        loop {
            match &self.run.phase {
                Phase::Going => {}
                Phase::Waiting(waiting) => return Step::Effect(waiting.effect.clone()),
                Phase::Ended(finished) => return Step::Finished(finished.clone()),
            }
            self.run.go_on(&self.program);
        }
    }

    /// Takes what became of the effect `id`, which `took` so long to perform.
    /// The core has no clock, and a join holds the time of each element
    /// (srd023-the-run R6.5).
    ///
    /// # Errors
    ///
    /// Returns why the outcome is none the engine waits for. It then waits as
    /// before.
    pub fn resume(
        &mut self,
        id: EffectId,
        outcome: Outcome,
        took: Duration,
    ) -> Result<(), ResumeError> {
        self.run.resume(&self.program, id, outcome, took)
    }

    /// Returns how long the whole run may take, counted from its start, when the
    /// machine bounds it. When that time has passed the host cancels the run, as
    /// [`cancel`](Self::cancel) says (srd023-the-run R4.10).
    #[must_use]
    pub fn max_duration(&self) -> Option<Duration> {
        self.program.max_duration
    }

    /// Ends the run where it is, because the host was asked to stop it. The step
    /// that it waits for ends with `CommandError`, and no transition follows
    /// (srd023-the-run R4.9). A run that has ended stays as it was.
    pub fn cancel(&mut self) -> Finished {
        self.run.cancel(&self.program)
    }

    /// Returns the run's record so far.
    #[must_use]
    pub fn record(&self) -> &Record {
        &self.run.record
    }

    /// Returns what the run has said to its reader so far, oldest first. A host
    /// prints each one as it comes, before the steps that follow it
    /// (srd023-the-run R2.3).
    #[must_use]
    pub fn notes(&self) -> &[Note] {
        &self.run.notes
    }
}

/// Everything of a run that changes.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Run {
    phase: Phase,
    /// The state the run is in, which is where a transition leads from the
    /// moment it is taken.
    state: String,
    /// The state the next step to end runs from.
    from: String,
    /// The signal that arrived.
    signal: String,
    iterations: u64,
    /// How many effects were given out.
    effects: u64,
    log: StepLog,
    record: Record,
    notes: Vec<Note>,
    /// The number of the step whose output is the summary.
    summary: Option<usize>,
    /// Whether the transition's marks are still to be taken, which its first
    /// step does (srd023-the-run R5.2).
    marks: bool,
    /// The `for_each` that runs.
    fan_out: Option<FanOut>,
    last: Option<Last>,
    /// The run's conversation with a model, empty in a run without one.
    conversation: Conversation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Phase {
    Going,
    Waiting(Waiting),
    Ended(Finished),
}

/// An effect a host performs, and the step it is of.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Waiting {
    effect: Effect,
    step: At,
}

/// Where a tool runs: its transition, and its number when it is of an element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct At {
    route: RouteId,
    tool: ToolId,
    index: Option<usize>,
}

/// What the log does not hold of the step that ended last.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Last {
    from: String,
    next: String,
    error: Option<String>,
}

/// A step that has ended, by the names the log and the record give it.
struct Ended<'a> {
    tool: &'a str,
    label: Option<&'a String>,
    index: Option<usize>,
    decided: Decided,
}

impl Run {
    fn new(initial: String, request: Option<&[u8]>) -> Self {
        Self {
            phase: Phase::Going,
            from: initial.clone(),
            state: initial,
            signal: SEED.to_owned(),
            iterations: 0,
            effects: 0,
            log: StepLog::new(request),
            record: Record::default(),
            notes: Vec::new(),
            summary: None,
            marks: false,
            fan_out: None,
            last: None,
            conversation: Conversation::default(),
        }
    }

    /// Takes the next element or the join of the loop that runs, or else the
    /// transition for the state and the signal, or ends the run.
    fn go_on(&mut self, program: &Program) {
        if let Some(fan_out) = self.fan_out.take() {
            self.next_element(program, fan_out);
        } else if let Some(status) = program.ends(&self.state) {
            self.end(status);
        } else if let Some(route) = program.leaving(&self.state, &self.signal) {
            self.take(program, route);
        } else {
            self.end(Status::Failed);
        }
    }

    /// Takes a transition and starts what it runs.
    fn take(&mut self, program: &Program, id: RouteId) {
        let route = program.route(id);
        match &route.runs {
            Runs::Nothing => self.enter(route, None, &route.next),
            Runs::Tool(tool) => {
                self.enter(route, Some(program.name(*tool)), &route.next);
                let (route, tool, index) = (id, *tool, None);
                self.start(program, At { route, tool, index });
            }
            Runs::Chosen(tools) => {
                self.enter(route, Some(CHOSEN), &route.next);
                self.choose(program, id, tools);
            }
            Runs::Each(each) => {
                let items = self.items(each);
                // An empty array joins at once (R-MACH-017), so the run is not
                // in the transition's own next state.
                let next = match &items {
                    Ok(items) if items.is_empty() => &each.join.next,
                    Ok(_) | Err(_) => &route.next,
                };
                let tool = each.action.only().map(|tool| program.name(tool));
                self.enter(route, tool, next);
                match items {
                    Ok(items) => self.fan_out = Some(FanOut::new(id, &items)),
                    Err(reason) => self.settle(program, route, Ended::reason(ITEMS, route, reason)),
                }
            }
        }
    }

    /// Moves to the state a transition leads to, and records that it was taken
    /// to run `tool`.
    fn enter(&mut self, route: &Route, tool: Option<&str>, next: &str) {
        self.from = mem::replace(&mut self.state, next.to_owned());
        self.marks = true;
        self.record.push(Entry::Transition {
            state: self.from.clone(),
            signal: self.signal.clone(),
            tool: tool.map(str::to_owned),
            label: route.label.clone(),
            next: next.to_owned(),
        });
    }

    /// Runs the tool that the message names, with the arguments that it gives
    /// (srd023-the-run R9.2, R9.4).
    fn choose(&mut self, program: &Program, id: RouteId, tools: &BTreeMap<String, ToolId>) {
        let message = self.log.last().map_or(&[][..], |step| &step.output);
        let chosen = Chosen::read(message).and_then(|Chosen { tool, arguments }| {
            let tool = program.choice(tools, &tool)?;
            Ok((tool, arguments))
        });
        let (tool, arguments) = match chosen {
            Ok(chosen) => chosen,
            Err(reason) => {
                let route = program.route(id);
                return self.settle(program, route, Ended::reason(CHOSEN, route, reason));
            }
        };
        let (route, index) = (id, None);
        let at = At { route, tool, index };
        let declared = &program.tool(tool).declared;
        if let Some(fault) = message::given(declared, &arguments, &program.types()) {
            let decided = chat::rejected(&declared.name.value, &fault);
            return self.finish(program, at, decided, Duration::ZERO);
        }
        let arguments = match arguments.as_str() {
            Chosen::NULL => Chosen::NONE.to_owned(),
            _ => arguments,
        };
        self.log.give(Some(LogStep {
            tool: CHOSEN.to_owned(),
            label: None,
            signal: self.signal.clone(),
            output: arguments.into_bytes(),
        }));
        self.start(program, at);
    }

    /// Reads the array a `for_each` runs over (srd023-the-run R6.1).
    fn items(&self, each: &Each) -> Result<Vec<Value>, String> {
        match each.items.read(&self.log).map(|read| read.value()) {
            Ok(Value::Array(items)) => Ok(items),
            Ok(_) => Err(format!(
                "for_each items selector {:?} did not resolve to an array",
                each.items.text()
            )),
            Err(error) => Err(format!("for_each items: {error}")),
        }
    }

    /// Starts the step of the next element, or ends the loop with its join.
    fn next_element(&mut self, program: &Program, fan_out: FanOut) {
        let id = fan_out.route;
        let route = program.route(id);
        let Runs::Each(each) = &route.runs else {
            return;
        };
        let Some((index, element)) = fan_out.element() else {
            self.log.bind(None);
            let (signal, output) = fan_out.join(each);
            let ended = Ended {
                tool: JOIN,
                label: each.join.label.as_ref(),
                index: None,
                decided: Decided::raised(&signal, output),
            };
            self.state.clone_from(&each.join.next);
            return self.settle(program, route, ended);
        };
        self.log.bind(Some(LogStep {
            tool: each.binding.clone(),
            label: None,
            signal: SEED.to_owned(),
            output: json::json(element).into_bytes(),
        }));
        let tool = each.action.tool(index, element);
        self.fan_out = Some(fan_out);
        match tool {
            Ok(tool) => {
                let (route, index) = (id, Some(index));
                self.start(program, At { route, tool, index });
            }
            Err(reason) => {
                let ended = Ended {
                    index: Some(index),
                    ..Ended::reason(DISPATCH, route, reason)
                };
                self.element(program, route, ended, Duration::ZERO);
            }
        }
    }

    /// Starts the step of a tool: the core ends it here, or a host gets its
    /// effect.
    fn start(&mut self, program: &Program, at: At) {
        let tool = program.tool(at.tool);
        // An element's tool reads the element, and not the message, which is
        // the step's before it (srd023-the-run R4.8).
        let misfit = match (at.index, self.log.last()) {
            (None, Some(message)) => {
                let types = program.types();
                message::received(&tool.declared, &self.signal, &message.output, &types)
            }
            _ => None,
        };
        if let Some(reason) = misfit {
            return self.finish(program, at, Decided::failed(reason), Duration::ZERO);
        }
        let cap = self.log.last().and_then(|step| program.cap(&step.tool));
        let name = program.name(at.tool);
        match tool
            .runner
            .begin(name, &self.log, &mut self.conversation, cap)
        {
            Ok(request) => self.ask(program, at, request),
            Err(decided) => self.finish(program, at, decided, Duration::ZERO),
        }
    }

    fn ask(&mut self, program: &Program, at: At, request: Request) {
        self.effects += 1;
        self.phase = Phase::Waiting(Waiting {
            effect: Effect {
                id: EffectId(self.effects),
                tool: program.name(at.tool).to_owned(),
                limit: program.command_timeout,
                request,
            },
            step: at,
        });
    }

    fn resume(
        &mut self,
        program: &Program,
        id: EffectId,
        outcome: Outcome,
        took: Duration,
    ) -> Result<(), ResumeError> {
        let at = match &self.phase {
            Phase::Waiting(waiting) if waiting.effect.id == id => waiting.step,
            _ => return Err(ResumeError::NotWaiting(id)),
        };
        let runner = &program.tool(at.tool).runner;
        let limit = program.command_timeout;
        let ended = runner.end(outcome, &self.log, &mut self.conversation, limit);
        let decided = ended.ok_or(ResumeError::Kind(id))?;
        self.phase = Phase::Going;
        self.finish(program, at, decided, took);
        Ok(())
    }

    /// Ends the step of a tool, whose message has to be of the type the tool
    /// declares for its signal (srd023-the-run R4.3).
    fn finish(&mut self, program: &Program, at: At, mut decided: Decided, took: Duration) {
        self.log.give(None);
        let declared = &program.tool(at.tool).declared;
        if let Some(signal) = &decided.signal
            && let Some(reason) = message::sent(declared, signal, &decided.output, &program.types())
        {
            decided = Decided::failed(reason);
        }
        let route = program.route(at.route);
        let ended = Ended {
            tool: &declared.name.value,
            label: route.label.as_ref(),
            index: at.index,
            decided,
        };
        if at.index.is_some() {
            self.element(program, route, ended, took);
        } else {
            self.settle(program, route, ended);
        }
    }

    /// Ends the step of an element, and the loop too when no iteration is left
    /// for the next element or the join (srd023-the-run R4.4).
    fn element(&mut self, program: &Program, route: &Route, ended: Ended<'_>, took: Duration) {
        let (Some(mut fan_out), Runs::Each(each)) = (self.fan_out.take(), &route.runs) else {
            return;
        };
        let signal = ended.decided.signal.as_deref().unwrap_or(COMMAND_ERROR);
        fan_out.end(each, ended.tool, signal, &ended.decided, took);
        self.step(program, route, ended);
        if self.is_spent(program) {
            self.log.bind(None);
            BUDGET_EXHAUSTED.clone_into(&mut self.signal);
        } else {
            self.fan_out = Some(fan_out);
        }
    }

    /// Adds a step that has ended, which is one iteration, and returns the
    /// signal it ended with.
    fn step(&mut self, program: &Program, route: &Route, ended: Ended<'_>) -> String {
        let Decided {
            signal,
            output,
            error,
            json: _,
        } = ended.decided;
        self.iterations += 1;
        let signal = signal.unwrap_or_else(|| COMMAND_ERROR.to_owned());
        if signal == COMMAND_ERROR {
            self.notes.push(Note::Failed {
                tool: ended.tool.to_owned(),
                output: said(&output, error.as_ref()),
            });
        }
        self.record.push(Entry::Step {
            tool: ended.tool.to_owned(),
            label: ended.label.cloned(),
            signal: signal.clone(),
            index: ended.index,
        });
        self.log.push(LogStep {
            tool: ended.tool.to_owned(),
            label: ended.label.cloned(),
            signal: signal.clone(),
            output,
        });
        let marks = mem::take(&mut self.marks);
        if marks && route.summary || program.summary_signal.as_ref() == Some(&signal) {
            self.summary = self.log.steps().len().checked_sub(1);
        }
        if marks {
            self.report(route);
        }
        let from = mem::replace(&mut self.from, self.state.clone());
        let next = self.state.clone();
        self.last = Some(Last { from, next, error });
        signal
    }

    /// Says the field of the step that ended last which the transition reports.
    /// A null, an array, and an object are not said (srd023-the-run R5.3).
    fn report(&mut self, route: &Route) {
        let Some((path, selector)) = &route.report else {
            return;
        };
        let Ok(read) = selector.read(&self.log) else {
            return;
        };
        let value = read.value();
        if value.is_string() || value.is_number() || value.is_boolean() {
            self.notes.push(Note::Reported {
                label: route.label.clone(),
                path: path.clone(),
                value: go::bare(&value),
            });
        }
    }

    /// Adds a step that has ended, and the signal that arrives after it: its
    /// own, or `BudgetExhausted` once the iterations or the tokens are used up
    /// (srd023-the-run R4.4, R9.6).
    fn settle(&mut self, program: &Program, route: &Route, ended: Ended<'_>) {
        let signal = self.step(program, route, ended);
        self.signal = if self.is_spent(program) {
            BUDGET_EXHAUSTED.to_owned()
        } else {
            signal
        };
    }

    fn is_spent(&self, program: &Program) -> bool {
        let tokens = self.conversation.tokens.sum();
        self.iterations >= program.max_iterations
            || program.max_tokens.is_some_and(|most| tokens >= most)
    }

    fn cancel(&mut self, program: &Program) -> Finished {
        let at = match &self.phase {
            Phase::Ended(finished) => return finished.clone(),
            Phase::Waiting(waiting) => Some(waiting.step),
            Phase::Going => None,
        };
        if let Some(at) = at {
            let decided = Decided::failed(format!("cancelled: {}", program.name(at.tool)));
            self.finish(program, at, decided, Duration::ZERO);
        }
        self.end(Status::Cancelled)
    }

    fn end(&mut self, status: Status) -> Finished {
        self.record.push(Entry::End {
            state: self.state.clone(),
            status,
            iterations: self.iterations,
        });
        let steps = self.log.steps();
        let summary = self.summary.and_then(|number| steps.get(number));
        let last = self.last.take().zip(steps.last());
        let finished = Finished {
            status,
            state: self.state.clone(),
            iterations: self.iterations,
            tokens: self.conversation.tokens,
            summary: summary.map_or(Vec::new(), |step| step.output.clone()),
            notes: self.notes.clone(),
            last: last.map(|(last, step)| LastStep {
                tool: step.tool.clone(),
                state: last.from,
                signal: step.signal.clone(),
                next: last.next,
                output: said(&step.output, last.error.as_ref()),
            }),
        };
        self.phase = Phase::Ended(finished.clone());
        finished
    }
}

impl<'a> Ended<'a> {
    /// Returns the end of a step that no tool ran for, with the reason.
    fn reason(name: &'a str, route: &'a Route, reason: String) -> Self {
        Self {
            tool: name,
            label: route.label.as_ref(),
            index: None,
            decided: Decided::failed(reason),
        }
    }
}

/// Returns what the lines for a reader hold of a step: its output, or in place
/// of an empty one the reason there is none (srd023-the-run R2.3).
fn said(output: &[u8], error: Option<&String>) -> Vec<u8> {
    match error {
        Some(error) if output.is_empty() => error.clone().into_bytes(),
        _ => output.to_owned(),
    }
}

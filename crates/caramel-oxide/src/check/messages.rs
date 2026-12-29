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

//! What a step a label addresses may end with: its signals, and the fields of
//! each one's message (R-MACH-009, R-TOOL-001).

use std::collections::BTreeSet;

use crate::model::{Action, DispatchRow, Located, Part, Selector, Transition};

use super::closure::{Closure, Types, message};
use super::facts::{COMMAND_ERROR, Facts, SEED};
use super::fields::Form;
use super::reach::{ARGUMENTS_REJECTED, Kept, Published, Reach, Source, signals};
use super::reads::operation;

/// The label of a run's request.
pub(super) const REQUEST: &str = "seed";

/// How the name of a signal ends that says a step failed. A selector without
/// a signal is not held against the message of one.
const FAILURES: [&str; 9] = [
    "Failed",
    "Error",
    "Rejected",
    "Exhausted",
    "Timeout",
    "TimedOut",
    "Unauthorized",
    "Unavailable",
    "Throttled",
];

/// How many fan-outs over one another's joins are followed before the form of
/// an element is open.
const MAX_FAN_OUTS: usize = 3;

/// One message a step may produce.
pub(super) struct Message<'s> {
    /// The signal the step ends with.
    pub(super) signal: &'s str,
    /// The fields of its body.
    pub(super) form: Form<'s>,
}

/// What a step may end with.
pub(super) struct Ends<'s> {
    /// Its messages.
    pub(super) messages: Vec<Message<'s>>,
    /// Whether it may end with other signals, which nothing declares.
    pub(super) open: bool,
}

impl Ends<'_> {
    /// Reports whether the step emits `signal`, as far as anything says.
    pub(super) fn emits(&self, signal: &str) -> bool {
        self.open || self.messages.iter().any(|at| at.signal == signal)
    }
}

/// The messages of one machine's steps.
pub(super) struct Messages<'s> {
    pub(super) closure: &'s Closure<'s>,
    pub(super) facts: &'s Facts<'s>,
    pub(super) types: &'s Types<'s>,
    pub(super) reach: &'s Reach<'s>,
    /// What the reads that name a signal found along the roads.
    pub(super) found: Kept<'s>,
}

impl<'s> Messages<'s> {
    /// Returns every step that publishes `label` on some path to where
    /// `published` is kept and may end with `signal`, as `ends` says, whether
    /// or not a newer step publishes it after.
    pub(super) fn older(
        &self,
        published: &Published<'s>,
        label: &str,
        signal: &str,
        depth: usize,
        ends: impl Fn(Source<'s>) -> bool,
    ) -> BTreeSet<Source<'s>> {
        let found = &self.found;
        self.reach
            .older(found, published, label, signal, depth, ends)
    }

    /// Returns what the step that `source` published `label` with ends with.
    pub(super) fn ends(&self, label: &str, source: Source<'s>) -> Ends<'s> {
        self.ends_below(label, source, 0)
    }

    /// Returns the messages `selector` may find, each with its source: those
    /// of the steps that may be the newest of its label, which are the newest
    /// that ended with its signal where it names one.
    pub(super) fn found(
        &self,
        published: &Published<'s>,
        selector: &Selector,
    ) -> Vec<(Source<'s>, Message<'s>)> {
        self.found_below(published, selector, 0)
    }

    fn found_below(
        &self,
        published: &Published<'s>,
        selector: &Selector,
        depth: usize,
    ) -> Vec<(Source<'s>, Message<'s>)> {
        let Some(newest) = published.newest(&selector.label) else {
            return Vec::new();
        };
        let ended = |sources: &BTreeSet<Source<'s>>| {
            let messages = sources.iter().flat_map(|source| {
                let ends = self.ends_below(&selector.label, *source, depth);
                let read = self.read(ends.messages, selector.signal.as_deref());
                read.into_iter().map(|message| (*source, message))
            });
            messages.collect::<Vec<_>>()
        };
        let found = ended(&newest);
        if let Some(signal) = selector.signal.as_deref()
            && found.is_empty()
        {
            // An older step that ends with the signal is read where no newest
            // one does. One that cannot end with it gives no message.
            let ends = |source| {
                self.ends_below(&selector.label, source, depth)
                    .emits(signal)
            };
            let older = self.older(published, &selector.label, signal, depth, ends);
            return ended(&older);
        }
        found
    }

    /// Returns the messages of one step that a read is held against: the one of
    /// `signal`, or for a read without a signal every one of a step that did
    /// not fail. A step may say some of its ends with nothing, and those are
    /// not what a path reads unless the step has no other.
    fn read(&self, mut messages: Vec<Message<'s>>, signal: Option<&str>) -> Vec<Message<'s>> {
        if let Some(signal) = signal {
            messages.retain(|message| message.signal == signal);
            return messages;
        }
        let failed = |signal: &str| FAILURES.iter().any(|end| signal.ends_with(end));
        messages.retain(|message| !failed(message.signal));
        let nothing = |message: &Message<'_>| matches!(message.form, Form::Nothing);
        if !messages.iter().all(nothing) {
            messages.retain(|message| !nothing(message));
        }
        let unnamed = messages.into_iter().map(|message| Message {
            form: message.form.unnamed(self.types),
            ..message
        });
        unnamed.collect()
    }

    fn ends_below(&self, label: &str, source: Source<'s>, depth: usize) -> Ends<'s> {
        let message = |signal, form| Message { signal, form };
        match source {
            Source::Outside => Ends {
                messages: vec![message(SEED, Form::Open)],
                open: label != REQUEST,
            },
            Source::Step { transition, tool } => {
                let mut ends = self.tool(tool);
                let action = self.transition(transition).action.as_ref();
                if action.is_some_and(|action| action.value == Action::Chosen) {
                    ends.messages.push(message(ARGUMENTS_REJECTED, Form::Plain));
                }
                ends
            }
            Source::Unrun { transition } => {
                let fans_out = self.transition(transition).for_each.is_some();
                let signal = if fans_out {
                    COMMAND_ERROR
                } else {
                    ARGUMENTS_REJECTED
                };
                Ends {
                    messages: vec![message(signal, Form::Plain)],
                    open: false,
                }
            }
            Source::Join { transition } => self.join(transition, depth),
            Source::Item { transition, row } => Ends {
                messages: self
                    .elements(transition, row, depth)
                    .into_iter()
                    .map(|form| message(SEED, form.bound()))
                    .collect(),
                open: false,
            },
        }
    }

    fn transition(&self, index: usize) -> &'s Transition {
        &self.facts.machine.transitions[index].value
    }

    /// Returns what a tool's step ends with. The engine ends any step with
    /// `CommandError`, whose message is a text unless the tool declares it.
    fn tool(&self, name: &str) -> Ends<'s> {
        let declared = self.closure.tools.get(name).map(|tool| &tool.value);
        let operation = declared.and_then(|tool| operation(self.closure, tool));
        let signals = declared.and_then(|tool| signals(self.closure, tool));
        let open = signals.is_none() || self.closure.networked.contains(name);
        let mut messages: Vec<Message<'_>> = Vec::new();
        for signal in signals.into_iter().flatten() {
            let typed = declared.and_then(|tool| message(tool, signal));
            let form = match (operation, typed) {
                _ if open => Form::Open,
                (Some(operation), _) => Form::answer(operation),
                (None, Some(typed)) => Form::message(self.types, typed),
                (None, None) => Form::Open,
            };
            messages.push(Message { signal, form });
        }
        if messages.iter().all(|at| at.signal != COMMAND_ERROR) {
            messages.push(Message {
                signal: COMMAND_ERROR,
                form: Form::Plain,
            });
        }
        Ends { messages, open }
    }

    /// Returns what a fan-out's join ends with. An expectation says more of an
    /// element's outcome than its type, and leaves the output open.
    fn join(&self, transition: usize, depth: usize) -> Ends<'s> {
        let step = self.transition(transition);
        let each = step.for_each.as_ref();
        let join = each.and_then(|each| each.value.join.as_ref());
        let refused = each.and_then(|each| each.value.refused());
        let signals = join.map(|join| {
            let join = &join.value;
            [&join.all_success, &join.failed, &join.partial, &join.empty]
        });
        let signals = signals.into_iter().flatten().flatten();
        let mut elements = self.elements(transition, None, depth);
        let input = match elements.pop() {
            Some(only) if elements.is_empty() => only,
            _ => Form::Open,
        };
        let form = match &step.expect {
            Some(_) => Form::Open,
            None => Form::join(input),
        };
        let refused = refused.map(|at| (at, Form::Open));
        let messages = signals.map(|at| (at, form.clone())).chain(refused);
        Ends {
            messages: messages
                .map(|(at, form): (&Located<String>, _)| Message {
                    signal: &at.value,
                    form,
                })
                .collect(),
            open: false,
        }
    }

    /// Returns every form an element of a fan-out may have.
    fn elements(&self, transition: usize, row: Option<usize>, depth: usize) -> Vec<Form<'s>> {
        let each = self.transition(transition).for_each.as_ref();
        let items = each.and_then(|each| each.value.items.as_ref());
        let (Some(each), Some(items), Some(before)) = (each, items, self.reach.before(transition))
        else {
            return vec![Form::Open];
        };
        if depth >= MAX_FAN_OUTS {
            return vec![Form::Open];
        }
        let dispatch = each.value.dispatch.as_ref().map(|at| &at.value);
        let kind = dispatch.and_then(|dispatch| {
            let row: &DispatchRow = dispatch.actions.get(row?)?;
            Some((
                dispatch.field.as_ref()?.value.as_str(),
                row.kind.value.as_str(),
            ))
        });
        let mut elements = Vec::new();
        for (_, message) in self.found_below(before, &items.value, depth + 1) {
            let arrays = match items.value.part() {
                Part::Field(path) => message.form.at(self.types, path),
                Part::Whole | Part::Source | Part::RequestId => Some(vec![Form::Open]),
            };
            // A message without the array is refused where it is read, and
            // gives no element.
            for array in arrays.into_iter().flatten() {
                elements.push(array.element(self.types, kind));
            }
        }
        elements
    }
}

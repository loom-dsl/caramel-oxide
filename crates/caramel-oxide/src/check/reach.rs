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

//! Which labels the steps of a run have published when a transition is taken,
//! along every path from the initial state (R-MACH-009).
//!
//! A path takes the transition that a step's signal fires, so a label counts
//! on it only when a step that can leave that signal comes before. Only the
//! labels that some read of the machine reads are followed. Of each, two
//! things are kept for each transition: whether every path publishes it, and
//! the steps that may be the newest to have published it on some path, which
//! are the ones a read finds. Both only change one way while the paths are
//! followed, so the search ends, also in a loop.
//!
//! A step that published a label before a newer one did on every path is not
//! kept in the record. A read that names a signal looks for it only when no
//! newest step ends with that signal. The roads the paths took are kept, each
//! with what its step published, and the older steps that may end with a
//! signal are followed along them once for each label and signal, for the
//! whole machine, and not again for each read.
//!
//! Every step answers to its transition's `label` and to the name of its tool.
//! The engine raises `CommandError` and `BudgetExhausted` after any step and
//! when a run starts (R-MACH-005), so they are taken with what is published by
//! then. A signal from outside, `<Id>Received` or `AwaitApproval` where no tool
//! emits it, arrives the same way.
//!
//! What a path publishes is a record of links, each step's link pointing at the
//! record before it, so a chain of steps shares what came before and copies
//! nothing. Only where paths meet is a record written out, with the labels
//! followed alone, and once for all the transitions that leave the state where
//! they meet, so what loading keeps grows with the machine and not with the
//! paths through it (srd018-the-verdict R7.1). A state's transitions are read
//! from the index.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::model::{Action, ForEach, Located, Tool, Transition};

use super::closure::{Closure, emits};
use super::facts::{AWAIT_APPROVAL, COMMAND_ERROR, Facts, LOOP_SIGNALS, SEED};
use super::reads::operation;

/// The signals a network action answers with beside those of its tool
/// (R-MACH-006).
const NETWORK_SIGNALS: [&str; 7] = [
    "Replied",
    "SendFailed",
    "Sent",
    "Dropped",
    "ChainExhausted",
    "Answers",
    "Deadline",
];

/// The signal of a chosen tool whose arguments do not conform (R-MACH-010).
pub(super) const ARGUMENTS_REJECTED: &str = "ArgumentsRejected";

/// What ends the name of a signal that a channel's arrival raises.
const RECEIVED: &str = "Received";

/// What published a label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Source<'s> {
    /// Whoever started the run, before its first step.
    Outside,
    /// The step of a transition, by its index, that ran `tool`. The elements of
    /// a fan-out are such steps too.
    Step { transition: usize, tool: &'s str },
    /// The step of a transition that ended before a tool ran: the arguments
    /// `$tool` was to run with do not conform, or a fan-out's array could not
    /// be read.
    Unrun { transition: usize },
    /// The join of a transition's fan-out.
    Join { transition: usize },
    /// The element a transition's fan-out bound, for a row of its dispatch.
    Item {
        transition: usize,
        row: Option<usize>,
    },
}

/// The labels published at one place.
///
/// A step publishes by adding one link to the record it was given, which it
/// shares with every other place that record reached, so following a chain of
/// steps copies no record. Where paths meet, what they publish is written out
/// in one link.
#[derive(Clone, Default)]
pub(super) struct Published<'s> {
    /// The newest link, or `None` where nothing is published.
    last: Option<Rc<Link<'s>>>,
    /// Where the record is kept, from which the roads lead back.
    at: Place,
}

/// Where a record of what is published is kept.
#[derive(Clone, Copy, Default)]
enum Place {
    /// Where no road leads back from: the record holds all that is known.
    #[default]
    Loose,
    /// Before the step of a transition, by its index.
    Before(usize),
    /// Anywhere in the machine, for a transition no path takes.
    Anywhere,
}

/// One link of a record of what is published.
enum Link<'s> {
    /// `label`, published from `source` after what `before` publishes.
    Step {
        before: Option<Rc<Link<'s>>>,
        label: &'s str,
        source: Source<'s>,
    },
    /// What the paths that met at one place publish, written out.
    Met(Labels<'s>),
}

/// The labels published at one place, written out.
#[derive(Clone, Default)]
struct Labels<'s> {
    /// The labels every path here publishes.
    always: BTreeSet<&'s str>,
    /// The steps that may be the newest to have published each label on some
    /// path here.
    newest: BTreeMap<&'s str, BTreeSet<Source<'s>>>,
}

/// What one road publishes: each label, with the step it is published from.
type Publishing<'s> = Vec<(&'s str, Source<'s>)>;

/// A road into a transition: the transition whose step led there, or `None`
/// for the start of a run, and what that step published on it.
type Road<'s> = (Option<usize>, Publishing<'s>);

/// A record met at a state: the record it was, the record it became, and
/// whether that changed it.
type Meeting<'s> = (Option<Rc<Link<'s>>>, Option<Rc<Link<'s>>>, bool);

/// The steps that publish a label and may end with a signal, on some road to
/// each transition, by its index; `None` where there is none.
type Older<'s> = Rc<Vec<Option<Rc<BTreeSet<Source<'s>>>>>>;

/// The older steps that the reads naming a signal found along the roads, for
/// each label, signal, and depth, kept for the next read of the same.
#[derive(Default)]
pub(super) struct Kept<'s>(RefCell<BTreeMap<(String, String, usize), Older<'s>>>);

impl<'s> Published<'s> {
    /// Reports whether every path here publishes `label`.
    pub(super) fn always(&self, label: &str) -> bool {
        for link in self.links() {
            match link {
                Link::Step { label: step, .. } if *step == label => return true,
                Link::Step { .. } => {}
                Link::Met(labels) => return labels.always.contains(label),
            }
        }
        false
    }

    /// Returns the steps that may be the newest to have published `label` on
    /// some path here, or `None` where no path publishes it.
    pub(super) fn newest(&self, label: &str) -> Option<BTreeSet<Source<'s>>> {
        for link in self.links() {
            match link {
                Link::Step {
                    label: step,
                    source,
                    ..
                } if *step == label => return Some(BTreeSet::from([*source])),
                Link::Step { .. } => {}
                Link::Met(labels) => return labels.newest.get(label).cloned(),
            }
        }
        None
    }

    /// Returns the steps that the record itself names as publishing `label`:
    /// each of its links, and the newest where it is written out.
    fn held(&self, label: &str) -> BTreeSet<Source<'s>> {
        let mut held = BTreeSet::new();
        for link in self.links() {
            match link {
                Link::Step {
                    label: step,
                    source,
                    ..
                } if *step == label => {
                    held.insert(*source);
                }
                Link::Step { .. } => {}
                Link::Met(labels) => held.extend(labels.newest.get(label).into_iter().flatten()),
            }
        }
        held
    }

    /// Publishes `label` from `source`, which is then the newest there.
    pub(super) fn publish(&mut self, label: &'s str, source: Source<'s>) {
        let before = self.last.take();
        self.last = Some(Rc::new(Link::Step {
            before,
            label,
            source,
        }));
    }

    /// Adds what another path here publishes, and reports whether that changed
    /// anything.
    fn meet(&mut self, other: &Self) -> bool {
        if same(self.last.as_ref(), other.last.as_ref()) {
            return false;
        }
        let mut met = self.written();
        let changed = met.meet(&other.written());
        if changed {
            self.last = Some(Rc::new(Link::Met(met)));
        }
        changed
    }

    /// Returns what is published where exactly one of `paths` led.
    fn any(paths: impl IntoIterator<Item = Self>) -> Option<Self> {
        paths.into_iter().reduce(|mut met, path| {
            met.meet(&path);
            met
        })
    }

    /// Returns the links of the record, the newest first.
    fn links(&self) -> impl Iterator<Item = &Link<'s>> {
        std::iter::successors(self.last.as_deref(), |link| match link {
            Link::Step { before, .. } => before.as_deref(),
            Link::Met(_) => None,
        })
    }

    /// Returns what is published here, written out.
    fn written(&self) -> Labels<'s> {
        let mut steps = Vec::new();
        let mut written = Labels::default();
        for link in self.links() {
            match link {
                Link::Step { label, source, .. } => steps.push((*label, *source)),
                Link::Met(labels) => written = labels.clone(),
            }
        }
        for (label, source) in steps.into_iter().rev() {
            written.publish(label, source);
        }
        written
    }
}

/// Returns the steps of `now` and of `more`, sharing either where it holds
/// the other.
fn joined<'s>(
    now: Option<Rc<BTreeSet<Source<'s>>>>,
    more: &Rc<BTreeSet<Source<'s>>>,
) -> Rc<BTreeSet<Source<'s>>> {
    match now {
        None => Rc::clone(more),
        Some(now) if Rc::ptr_eq(&now, more) || more.is_subset(&now) => now,
        Some(now) if now.is_subset(more) => Rc::clone(more),
        Some(now) => Rc::new(now.union(more).copied().collect()),
    }
}

/// Reports whether two records are one.
fn same(one: Option<&Rc<Link<'_>>>, other: Option<&Rc<Link<'_>>>) -> bool {
    match (one, other) {
        (Some(one), Some(other)) => Rc::ptr_eq(one, other),
        (None, None) => true,
        _ => false,
    }
}

impl Drop for Link<'_> {
    /// Unlinks a chain of steps one link at a time: dropping each link within
    /// the one after it would take the stack as deep as the chain is long.
    fn drop(&mut self) {
        let mut next = match self {
            Link::Step { before, .. } => before.take(),
            Link::Met(_) => None,
        };
        while let Some(link) = next {
            next = match Rc::try_unwrap(link) {
                Ok(mut link) => match &mut link {
                    Link::Step { before, .. } => before.take(),
                    Link::Met(_) => None,
                },
                // Another record shares the rest of the chain.
                Err(_) => None,
            };
        }
    }
}

impl<'s> Labels<'s> {
    /// Publishes `label` from `source`, which is then the newest there.
    fn publish(&mut self, label: &'s str, source: Source<'s>) {
        self.always.insert(label);
        self.newest.insert(label, BTreeSet::from([source]));
    }

    /// Adds what another path here publishes, and reports whether that changed
    /// anything.
    fn meet(&mut self, other: &Self) -> bool {
        let before = self.always.len();
        self.always.retain(|label| other.always.contains(label));
        let mut changed = self.always.len() != before;
        for (label, sources) in &other.newest {
            let known = self.newest.entry(label).or_default();
            for source in sources {
                changed |= known.insert(*source);
            }
        }
        changed
    }
}

/// What is published when each transition of a machine is taken.
pub(super) struct Reach<'s> {
    closure: &'s Closure<'s>,
    facts: &'s Facts<'s>,
    /// The signals that arrive from outside any step.
    outside: Vec<&'s str>,
    /// The labels some read reads, the only ones followed.
    followed: BTreeSet<String>,
    /// By the transition's index, `None` where no path leads.
    before: Vec<Option<Published<'s>>>,
    /// By the transition's index, the roads that lead into it.
    roads: Vec<BTreeSet<Road<'s>>>,
    /// By the transition's index, the transitions its roads lead into.
    onward: Vec<BTreeSet<usize>>,
    /// The transitions whose paths changed since their step was followed.
    pending: BTreeSet<usize>,
    /// The transition whose step is followed, `None` at the start of a run.
    from: Option<usize>,
}

impl<'s> Reach<'s> {
    /// Follows every path of the closure's machine from its initial state, with
    /// the labels of `seeds` published by whoever starts the run, for the
    /// labels of `followed`.
    pub(super) fn new(
        closure: &'s Closure<'s>,
        facts: &'s Facts<'s>,
        seeds: &[&'s str],
        followed: BTreeSet<String>,
    ) -> Self {
        let transitions = facts.machine.transitions.len();
        let mut reach = Self {
            closure,
            facts,
            outside: outside(closure, facts),
            followed,
            before: vec![None; transitions],
            roads: vec![BTreeSet::new(); transitions],
            onward: vec![BTreeSet::new(); transitions],
            pending: BTreeSet::new(),
            from: None,
        };
        let mut start = Published::default();
        let mut on = Vec::new();
        for label in seeds {
            reach.publish(&mut start, &mut on, label, Source::Outside);
        }
        if let Some(initial) = &facts.machine.initial_state {
            reach.arrive(&initial.value, &[SEED], &start, &on);
        }
        while let Some(index) = reach.pending.pop_first() {
            reach.follow(index);
        }
        reach
    }

    /// Reports whether the paths are followed for `label`: whether some read
    /// reads it.
    pub(super) fn follows(&self, label: &str) -> bool {
        self.followed.contains(label)
    }

    /// Returns what is published when a transition is taken, or `None` when no
    /// path takes it.
    pub(super) fn before(&self, transition: usize) -> Option<&Published<'s>> {
        self.before.get(transition)?.as_ref()
    }

    /// Returns every step that publishes `label` on some path to where
    /// `published` is kept and may end with `signal`, as `ends` says of it at
    /// `depth`, whether or not a newer step publishes the label after it.
    /// What the roads give is kept in `found`.
    pub(super) fn older(
        &self,
        found: &Kept<'s>,
        published: &Published<'s>,
        label: &str,
        signal: &str,
        depth: usize,
        ends: impl Fn(Source<'s>) -> bool,
    ) -> BTreeSet<Source<'s>> {
        let held = published.held(label).into_iter();
        let mut older: BTreeSet<Source<'s>> = held.filter(|source| ends(*source)).collect();
        if let Place::Before(transition) = published.at {
            let along = self.along(found, label, signal, depth, &ends);
            older.extend(along[transition].iter().flat_map(|found| found.iter()));
        }
        older
    }

    /// Returns the steps that publish `label` and may end with `signal` on
    /// some road to each transition, following the roads once for the whole
    /// machine and keeping what it found for the next read of the same.
    /// Where a transition's roads find nothing new, it shares the steps found
    /// before it.
    fn along(
        &self,
        kept: &Kept<'s>,
        label: &str,
        signal: &str,
        depth: usize,
        ends: &impl Fn(Source<'s>) -> bool,
    ) -> Older<'s> {
        let key = (label.to_owned(), signal.to_owned(), depth);
        if let Some(found) = kept.0.borrow().get(&key) {
            return Rc::clone(found);
        }
        let mut found: Vec<Option<Rc<BTreeSet<Source<'s>>>>> = vec![None; self.roads.len()];
        let mut pending: BTreeSet<usize> = (0..self.roads.len()).collect();
        while let Some(at) = pending.pop_first() {
            let mut now = found[at].clone();
            for (from, publishing) in &self.roads[at] {
                if let Some(before) = from.and_then(|from| found[from].as_ref()) {
                    now = Some(joined(now, before));
                }
                let named = publishing.iter().filter(|(name, _)| *name == label);
                for &(_, source) in named.filter(|(_, source)| ends(*source)) {
                    match &mut now {
                        Some(steps) if steps.contains(&source) => {}
                        Some(steps) => {
                            Rc::make_mut(steps).insert(source);
                        }
                        None => now = Some(Rc::new(BTreeSet::from([source]))),
                    }
                }
            }
            let grew = match (&now, &found[at]) {
                (Some(now), Some(was)) => now.len() != was.len(),
                (now, was) => now.is_some() != was.is_some(),
            };
            if grew {
                found[at] = now;
                pending.extend(&self.onward[at]);
            }
        }
        let found = Rc::new(found);
        kept.0.borrow_mut().insert(key, Rc::clone(&found));
        found
    }

    /// Returns what the whole machine publishes anywhere: the labels of
    /// `seeds` on every path, and each label any step publishes, from each
    /// step that publishes it, every one of which may be the newest.
    pub(super) fn anywhere(&self, seeds: &[&'s str]) -> Published<'s> {
        let mut all = Labels::default();
        for label in seeds {
            if self.follows(label) {
                all.publish(label, Source::Outside);
            }
        }
        let mut publish = |label: &'s str, source: Source<'s>| {
            if self.follows(label) {
                all.newest.entry(label).or_default().insert(source);
            }
        };
        for (index, transition) in self.facts.machine.transitions.iter().enumerate() {
            let step = &transition.value;
            let label = step.label.as_ref().map(text);
            let ran = if let Some(each) = &step.for_each {
                let each = &each.value;
                let join = each.join.as_ref();
                let joined = join.and_then(|join| join.value.label.as_ref());
                if let Some(joined) = joined {
                    publish(&joined.value, Source::Join { transition: index });
                }
                let tools = fan_out_tools(step, each).into_iter();
                tools.map(|(_, tool)| tool).collect()
            } else {
                let chosen = step.action.as_ref().map(|at| &at.value);
                if let (Some(Action::Chosen), Some(label)) = (chosen, label) {
                    publish(label, Source::Unrun { transition: index });
                }
                tools(self.closure, self.facts, step)
            };
            for tool in ran {
                let source = Source::Step {
                    transition: index,
                    tool,
                };
                for name in [Some(tool), label].into_iter().flatten() {
                    publish(name, source);
                }
            }
        }
        Published {
            last: Some(Rc::new(Link::Met(all))),
            at: Place::Anywhere,
        }
    }

    /// Publishes `label` from `source` where some read reads it, and adds it
    /// to `on`, what the step publishes on its road.
    fn publish(
        &self,
        published: &mut Published<'s>,
        on: &mut Publishing<'s>,
        label: &'s str,
        source: Source<'s>,
    ) {
        if self.follows(label) {
            published.publish(label, source);
            on.push((label, source));
        }
    }

    /// Brings what is published to a state on each of `signals`, and on every
    /// signal from outside, by a road on which the step followed published
    /// `on`.
    fn arrive(
        &mut self,
        state: &str,
        signals: &[&str],
        published: &Published<'s>,
        on: &[(&'s str, Source<'s>)],
    ) {
        self.arrive_on(state, published, on, |outside, signal| {
            outside.contains(&signal) || signals.contains(&signal)
        });
    }

    /// Brings what is published to a state on each signal that `raised` takes,
    /// given those from outside, by a road on which the step followed
    /// published `on`. The transitions that leave the state and held one
    /// record hold one again once the paths have met.
    fn arrive_on(
        &mut self,
        state: &str,
        published: &Published<'s>,
        on: &[(&'s str, Source<'s>)],
        raised: impl Fn(&[&str], &str) -> bool,
    ) {
        let facts = self.facts;
        // Each record met here, with what it became and whether that changed.
        let mut met: Vec<Meeting<'s>> = Vec::new();
        for &index in facts.leaving(state) {
            let step = &facts.machine.transitions[index].value;
            if !raised(&self.outside, &step.signal.value) {
                continue;
            }
            self.roads[index].insert((self.from, on.to_vec()));
            if let Some(from) = self.from {
                self.onward[from].insert(index);
            }
            let changed = match &mut self.before[index] {
                Some(before) => {
                    let shared = met
                        .iter()
                        .find(|(was, ..)| same(was.as_ref(), before.last.as_ref()));
                    if let Some((_, now, changed)) = shared {
                        before.last.clone_from(now);
                        *changed
                    } else {
                        let was = before.last.clone();
                        let changed = before.meet(published);
                        met.push((was, before.last.clone(), changed));
                        changed
                    }
                }
                unreached => {
                    *unreached = Some(Published {
                        last: published.last.clone(),
                        at: Place::Before(index),
                    });
                    true
                }
            };
            if changed {
                self.pending.insert(index);
            }
        }
    }

    /// Follows the paths on through a transition's step.
    fn follow(&mut self, index: usize) {
        let facts = self.facts;
        let step = &facts.machine.transitions[index].value;
        let Some(before) = self.before[index].clone() else {
            return;
        };
        self.from = Some(index);
        if let Some(each) = &step.for_each {
            self.fan_out(index, step, &each.value, &before);
        } else if step.action.is_some() {
            for (signals, after, on) in self.ended(index, step, &before) {
                self.arrive(&step.next.value, &signals, &after, &on);
            }
        } else if step.signal.value == AWAIT_APPROVAL
            && let Some(resume) = &facts.machine.resume_signal
        {
            // The run stopped before it took the transition (R-MACH-014).
            for state in [&step.state, &step.next] {
                self.arrive(&state.value, &[&resume.value], &before, &[]);
            }
        }
    }

    /// Returns each way a transition's step ends: the signals it can leave,
    /// what is published then, and what the step published.
    fn ended(
        &self,
        transition: usize,
        step: &'s Transition,
        before: &Published<'s>,
    ) -> Vec<(Vec<&'s str>, Published<'s>, Publishing<'s>)> {
        let label = step.label.as_ref().map(|label| label.value.as_str());
        let published = |source, name: Option<&'s str>| {
            let mut after = before.clone();
            let mut on = Vec::new();
            for name in [name, label].into_iter().flatten() {
                self.publish(&mut after, &mut on, name, source);
            }
            (after, on)
        };
        let raised = step.otherwise();
        let mut ends = Vec::new();
        for tool in tools(self.closure, self.facts, step) {
            let mut signals = self.signals(tool, &step.next.value);
            signals.extend(raised.map(|signal| signal.value.as_str()));
            let source = Source::Step { transition, tool };
            let (after, on) = published(source, Some(tool));
            ends.push((signals, after, on));
        }
        if matches!(
            step.action.as_ref().map(|at| &at.value),
            Some(Action::Chosen)
        ) {
            let (after, on) = published(Source::Unrun { transition }, None);
            ends.push((vec![ARGUMENTS_REJECTED], after, on));
        }
        ends
    }

    /// Returns the signals a tool can leave into `next`.
    fn signals(&self, name: &str, next: &str) -> Vec<&'s str> {
        let tool = self.closure.tools.get(name).map(|tool| &tool.value);
        let declared = tool.and_then(|tool| signals(self.closure, tool));
        if self.closure.networked.contains(name) {
            let mut signals = declared.unwrap_or_default();
            signals.extend(NETWORK_SIGNALS);
            return signals;
        }
        // A tool whose signals nothing declares may leave any of them.
        declared.unwrap_or_else(|| {
            let facts = self.facts;
            let leaving = facts.leaving(next).iter();
            let leaving = leaving.map(|index| &facts.machine.transitions[*index].value);
            leaving.map(|step| step.signal.value.as_str()).collect()
        })
    }

    /// Follows the paths on through a fan-out (srd023-the-run R4.4, R6).
    fn fan_out(
        &mut self,
        index: usize,
        step: &'s Transition,
        each: &'s ForEach,
        before: &Published<'s>,
    ) {
        let join = each.join.as_ref().map(|join| &join.value);
        let next = each.joins_in().unwrap_or(&step.next).value.as_str();
        let (ran, ran_on) = self.elements(index, step, each, before);
        // The array is empty or its order is refused, and the join follows no
        // element. It ends with no `CommandError`.
        let mut joined = before.clone();
        let mut on = Vec::new();
        self.publish_join(&mut joined, &mut on, index, each);
        let refused = each.refused();
        let empty = join.and_then(|join| join.empty.as_ref());
        self.arrive_on(next, &joined, &on, |outside, signal| {
            let mut unrun = [empty, refused].into_iter().flatten().map(text);
            unrun.any(|unrun| unrun == signal)
                || signal != COMMAND_ERROR && outside.contains(&signal)
        });
        // The join follows the elements that ran.
        if let Some(mut joined) = ran.clone() {
            let mut on = ran_on.clone();
            self.publish_join(&mut joined, &mut on, index, each);
            let ends = join.map(|join| [&join.all_success, &join.failed, &join.partial]);
            let ends: Vec<&str> = ends.into_iter().flatten().flatten().map(text).collect();
            self.arrive(next, &ends, &joined, &on);
        }
        // Without a join the step ends at its own `next`: the array could not be
        // read, or the budget was spent on an element.
        let mut cut = before.clone();
        let mut on = Vec::new();
        if let Some(label) = &step.label {
            self.publish(
                &mut cut,
                &mut on,
                &label.value,
                Source::Unrun { transition: index },
            );
        }
        if let Some(ran) = &ran {
            cut.meet(ran);
            on.extend(ran_on.iter().copied());
        }
        if next == step.next.value {
            // The statement has the label at the join's state.
            self.publish_join(&mut cut, &mut on, index, each);
        }
        self.arrive(&step.next.value, &[], &cut, &on);
    }

    /// Returns what is published once an element of a fan-out ran, or `None`
    /// when it names no tool to run, and what the elements published.
    fn elements(
        &self,
        transition: usize,
        step: &'s Transition,
        each: &'s ForEach,
        before: &Published<'s>,
    ) -> (Option<Published<'s>>, Publishing<'s>) {
        let label = step.label.as_ref().map(text);
        let mut on = Vec::new();
        let ran = Published::any(fan_out_tools(step, each).into_iter().map(|(_, tool)| {
            let mut after = before.clone();
            for name in [Some(tool), label].into_iter().flatten() {
                self.publish(&mut after, &mut on, name, Source::Step { transition, tool });
            }
            after
        }));
        (ran, on)
    }

    /// Publishes a fan-out's join label.
    fn publish_join(
        &self,
        published: &mut Published<'s>,
        on: &mut Publishing<'s>,
        transition: usize,
        each: &'s ForEach,
    ) {
        let label = each
            .join
            .as_ref()
            .and_then(|join| join.value.label.as_ref());
        if let Some(label) = label {
            self.publish(published, on, &label.value, Source::Join { transition });
        }
    }
}

fn text(at: &Located<String>) -> &str {
    &at.value
}

/// Returns the tools the elements of a fan-out run, each with the row of the
/// dispatch that names it.
pub(super) fn fan_out_tools<'s>(
    step: &'s Transition,
    each: &'s ForEach,
) -> Vec<(Option<usize>, &'s str)> {
    if let Some(dispatch) = &each.dispatch {
        let rows = dispatch.value.actions.iter().enumerate();
        return rows
            .map(|(row, action)| (Some(row), action.tool.value.as_str()))
            .collect();
    }
    match step.action.as_ref().map(|action| &action.value) {
        Some(Action::Tool(tool)) => vec![(None, tool)],
        Some(Action::Chosen) | None => Vec::new(),
    }
}

/// Returns the tools a transition without a fan-out may run: the one it names,
/// or for `$tool` every one the model may choose there (R-MACH-010).
pub(super) fn tools<'s>(
    closure: &Closure<'s>,
    facts: &Facts<'_>,
    step: &'s Transition,
) -> Vec<&'s str> {
    let next = step.next.value.as_str();
    match step.action.as_ref().map(|action| &action.value) {
        Some(Action::Tool(tool)) => vec![tool],
        Some(Action::Chosen) => {
            let declared = closure.tools.iter();
            let offered = declared.filter(|(name, tool)| {
                let routes = |signal: &str| facts.routes(next, signal);
                closure.selected.contains(*name)
                    && admits(&tool.value, next, facts.is_final(next), routes)
            });
            offered.map(|(name, _)| *name).collect()
        }
        None => Vec::new(),
    }
}

/// Says whether a model may choose `tool` where the `$tool` transition leads to
/// `target`: the tool is external, its `phases` include the state when it has
/// any, and the state `routes` each of its signals or is final (R-MACH-010,
/// R-TOOL-010).
pub(crate) fn admits(
    tool: &Tool,
    target: &str,
    is_final: bool,
    routes: impl Fn(&str) -> bool,
) -> bool {
    let phase = |phase: &Located<String>| phase.value == target;
    let signals = emits(tool);
    tool.is_external()
        && (tool.phases.is_empty() || tool.phases.iter().any(phase))
        && (is_final || !signals.is_empty() && signals.into_iter().all(routes))
}

/// Returns the signals a tool declares: its signature's, or those of the REST
/// operation that stands in for one (R-TOOL-001). `None` when it has neither.
pub(super) fn signals<'s>(closure: &Closure<'s>, tool: &'s Tool) -> Option<Vec<&'s str>> {
    if tool.signature.is_some() {
        return Some(emits(tool));
    }
    let operation = operation(closure, tool)?;
    let answers = operation.success.iter().chain(&operation.failures);
    let signals = answers.filter_map(|answer| answer.value.signal.as_ref());
    Some(signals.map(text).collect())
}

/// Returns the signals the machine takes that arrive from outside any step.
fn outside<'s>(closure: &Closure<'s>, facts: &Facts<'s>) -> Vec<&'s str> {
    let tools = closure.tools.values();
    let emitted: BTreeSet<&str> = tools.flat_map(|tool| emits(&tool.value)).collect();
    let arrives = |signal: &str| {
        (signal == AWAIT_APPROVAL || signal.len() > RECEIVED.len() && signal.ends_with(RECEIVED))
            && !emitted.contains(signal)
    };
    let taken = facts.machine.transitions.iter();
    let taken = taken.map(|transition| transition.value.signal.value.as_str());
    let arriving: BTreeSet<&str> = taken.filter(|signal| arrives(signal)).collect();
    LOOP_SIGNALS.into_iter().chain(arriving).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The step of transition `transition` that ran the tool `t`.
    fn step(transition: usize) -> Source<'static> {
        Source::Step {
            transition,
            tool: "t",
        }
    }

    /// Asserts that `published` reads as its record written out does.
    fn reads_as_written(published: &Published<'_>, case: &str) {
        let written = published.written();
        for label in ["a", "b", "c"] {
            let newest = written.newest.get(label).cloned();
            assert_eq!(published.newest(label), newest, "{case}: {label}");
            let always = written.always.contains(label);
            assert_eq!(published.always(label), always, "{case}: {label}");
        }
    }

    #[test]
    fn a_record_of_links_reads_as_it_does_written_out() {
        let mut first = Published::default();
        reads_as_written(&first, "nothing");
        first.publish("a", Source::Outside);
        first.publish("b", step(0));
        first.publish("a", step(1));
        reads_as_written(&first, "a chain");
        let mut other = first.clone();
        other.publish("c", step(2));
        other.publish("b", step(3));
        assert!(!first.clone().meet(&first), "a record met with itself");
        let mut met = first.clone();
        assert!(met.meet(&other), "another path publishes more");
        reads_as_written(&met, "two paths met");
        assert_eq!(
            met.newest("b"),
            Some(BTreeSet::from([step(0), step(3)])),
            "the newest of each path"
        );
        met.publish("a", step(1));
        met.publish("b", step(4));
        reads_as_written(&met, "a chain after the paths met");
        assert_eq!(
            met.newest("a"),
            Some(BTreeSet::from([step(1)])),
            "a step published again is the newest"
        );
        assert_eq!(
            met.held("b"),
            BTreeSet::from([step(0), step(3), step(4)]),
            "the record names the newest where the paths met, and each link after"
        );
        assert!(!met.always("c"), "one path does not publish c");
    }

    #[test]
    fn a_long_chain_of_steps_is_dropped_link_by_link() {
        let mut published = Published::default();
        for transition in 0..200_000 {
            published.publish("a", step(transition));
        }
        let shared = published.clone();
        drop(published);
        assert_eq!(shared.held("a").len(), 200_000);
        assert_eq!(shared.newest("a"), Some(BTreeSet::from([step(199_999)])));
    }
}

// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Which labels the steps of a run have published when a transition is taken,
//! along every path from the initial state (R-MACH-009).
//!
//! A path takes the transition that a step's signal fires, so a label counts
//! on it only when a step that can leave that signal comes before. Two sets are
//! kept for each transition: the labels every path publishes, and the steps
//! any path publishes a label with, which are the ones a read may find.
//! Both only change one way while the paths are followed, so the search ends,
//! also in a loop.
//!
//! Every step answers to its transition's `label` and to the name of its tool.
//! The engine raises `CommandError` and `BudgetExhausted` after any step and
//! when a run starts (R-MACH-005), so they are taken with what is published by
//! then. A signal from outside, `<Id>Received` or `AwaitApproval` where no tool
//! emits it, arrives the same way.
//!
//! What a path publishes is a record of links, each step's link pointing at the
//! record before it, so a chain of steps shares what came before and copies
//! nothing, and only where paths meet is a record written out
//! (srd018-the-verdict R7.1). A state's transitions are read from the index.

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
    /// The steps some path here publishes a label with, and whether one of
    /// those paths has no newer step of that label.
    sources: BTreeMap<&'s str, BTreeMap<Source<'s>, bool>>,
}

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

    /// Returns the steps that publish `label` on some path here, and whether
    /// each may be the newest of that label.
    pub(super) fn sources(&self, label: &str) -> Option<BTreeMap<Source<'s>, bool>> {
        let mut sources: Option<BTreeMap<Source<'s>, bool>> = None;
        // Whether no newer link than the one read published `label`.
        let mut newest = true;
        for link in self.links() {
            match link {
                Link::Step {
                    label: step,
                    source,
                    ..
                } if *step == label => {
                    let found = sources.get_or_insert_default();
                    found.entry(*source).or_insert(newest);
                    newest = false;
                }
                Link::Step { .. } => {}
                Link::Met(labels) => {
                    if let Some(met) = labels.sources.get(label) {
                        let found = sources.get_or_insert_default();
                        for (source, was) in met {
                            found.entry(*source).or_insert(*was && newest);
                        }
                    }
                }
            }
        }
        sources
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
        let same = match (&self.last, &other.last) {
            (Some(mine), Some(theirs)) => Rc::ptr_eq(mine, theirs),
            (None, None) => true,
            _ => false,
        };
        if same {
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
        let sources = self.sources.entry(label).or_default();
        for newest in sources.values_mut() {
            *newest = false;
        }
        sources.insert(source, true);
    }

    /// Adds what another path here publishes, and reports whether that changed
    /// anything.
    fn meet(&mut self, other: &Self) -> bool {
        let before = self.always.len();
        self.always.retain(|label| other.always.contains(label));
        let mut changed = self.always.len() != before;
        for (label, sources) in &other.sources {
            let known = self.sources.entry(label).or_default();
            for (source, newest) in sources {
                let was = known.insert(*source, *newest);
                let now = *newest || was == Some(true);
                known.insert(*source, now);
                changed |= was != Some(now);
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
    /// By the transition's index, `None` where no path leads.
    before: Vec<Option<Published<'s>>>,
    /// The transitions whose paths changed since their step was followed.
    pending: BTreeSet<usize>,
}

impl<'s> Reach<'s> {
    /// Follows every path of the closure's machine from its initial state, with
    /// the labels of `seeds` published by whoever starts the run.
    pub(super) fn new(closure: &'s Closure<'s>, facts: &'s Facts<'s>, seeds: &[&'s str]) -> Self {
        let mut reach = Self {
            closure,
            facts,
            outside: outside(closure, facts),
            before: vec![None; facts.machine.transitions.len()],
            pending: BTreeSet::new(),
        };
        let mut start = Published::default();
        for label in seeds {
            start.publish(label, Source::Outside);
        }
        if let Some(initial) = &facts.machine.initial_state {
            reach.arrive(&initial.value, &[SEED], &start);
        }
        while let Some(index) = reach.pending.pop_first() {
            reach.follow(index);
        }
        reach
    }

    /// Returns what is published when a transition is taken, or `None` when no
    /// path takes it.
    pub(super) fn before(&self, transition: usize) -> Option<&Published<'s>> {
        self.before.get(transition)?.as_ref()
    }

    /// Returns what the whole machine publishes anywhere: the labels of
    /// `seeds` on every path, and each label any step publishes, from each
    /// step that publishes it, every one of which may be the newest.
    pub(super) fn anywhere(&self, seeds: &[&'s str]) -> Published<'s> {
        let mut all = Labels::default();
        for label in seeds {
            all.publish(label, Source::Outside);
        }
        let mut publish = |label: &'s str, source: Source<'s>| {
            all.sources.entry(label).or_default().insert(source, true);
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
        }
    }

    /// Brings what is published to a state on each of `signals`, and on every
    /// signal from outside.
    fn arrive(&mut self, state: &str, signals: &[&str], published: &Published<'s>) {
        self.arrive_on(state, published, |outside, signal| {
            outside.contains(&signal) || signals.contains(&signal)
        });
    }

    /// Brings what is published to a state on each signal that `raised` takes,
    /// given those from outside.
    fn arrive_on(
        &mut self,
        state: &str,
        published: &Published<'s>,
        raised: impl Fn(&[&str], &str) -> bool,
    ) {
        let facts = self.facts;
        for &index in facts.leaving(state) {
            let step = &facts.machine.transitions[index].value;
            if !raised(&self.outside, &step.signal.value) {
                continue;
            }
            let changed = match &mut self.before[index] {
                Some(before) => before.meet(published),
                unreached => {
                    *unreached = Some(published.clone());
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
        if let Some(each) = &step.for_each {
            self.fan_out(index, step, &each.value, &before);
        } else if step.action.is_some() {
            for (signals, after) in self.ended(index, step, &before) {
                self.arrive(&step.next.value, &signals, &after);
            }
        } else if step.signal.value == AWAIT_APPROVAL
            && let Some(resume) = &facts.machine.resume_signal
        {
            // The run stopped before it took the transition (R-MACH-014).
            for state in [&step.state, &step.next] {
                self.arrive(&state.value, &[&resume.value], &before);
            }
        }
    }

    /// Returns each way a transition's step ends: the signals it can leave, and
    /// what is published then.
    fn ended(
        &self,
        transition: usize,
        step: &'s Transition,
        before: &Published<'s>,
    ) -> Vec<(Vec<&'s str>, Published<'s>)> {
        let label = step.label.as_ref().map(|label| label.value.as_str());
        let published = |source, name: Option<&'s str>| {
            let mut after = before.clone();
            for name in [name, label].into_iter().flatten() {
                after.publish(name, source);
            }
            after
        };
        let raised = step.expect.as_ref();
        let raised = raised.and_then(|expect| expect.value.otherwise.as_ref());
        let raised = raised.and_then(|otherwise| otherwise.value.signal.as_ref());
        let mut ends = Vec::new();
        for tool in tools(self.closure, self.facts, step) {
            let mut signals = self.signals(tool, &step.next.value);
            signals.extend(raised.map(|signal| signal.value.as_str()));
            let source = Source::Step { transition, tool };
            ends.push((signals, published(source, Some(tool))));
        }
        if matches!(
            step.action.as_ref().map(|at| &at.value),
            Some(Action::Chosen)
        ) {
            let after = published(Source::Unrun { transition }, None);
            ends.push((vec![ARGUMENTS_REJECTED], after));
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
        let next = join.and_then(|join| join.next.as_ref());
        let next = next.unwrap_or(&step.next).value.as_str();
        let ran = elements(index, step, each, before);
        // The array is empty or its order is refused, and the join follows no
        // element. It ends with no `CommandError`.
        let mut joined = before.clone();
        publish_join(&mut joined, index, each);
        let order = each.order.as_ref();
        let refused = order.and_then(|order| order.value.refused.as_ref());
        let empty = join.and_then(|join| join.empty.as_ref());
        self.arrive_on(next, &joined, |outside, signal| {
            let mut unrun = [empty, refused].into_iter().flatten().map(text);
            unrun.any(|unrun| unrun == signal)
                || signal != COMMAND_ERROR && outside.contains(&signal)
        });
        // The join follows the elements that ran.
        if let Some(mut joined) = ran.clone() {
            publish_join(&mut joined, index, each);
            let ends = join.map(|join| [&join.all_success, &join.failed, &join.partial]);
            let ends: Vec<&str> = ends.into_iter().flatten().flatten().map(text).collect();
            self.arrive(next, &ends, &joined);
        }
        // Without a join the step ends at its own `next`: the array could not be
        // read, or the budget was spent on an element.
        let mut cut = before.clone();
        if let Some(label) = &step.label {
            cut.publish(&label.value, Source::Unrun { transition: index });
        }
        if let Some(ran) = &ran {
            cut.meet(ran);
        }
        if next == step.next.value {
            // The statement has the label at the join's state.
            publish_join(&mut cut, index, each);
        }
        self.arrive(&step.next.value, &[], &cut);
    }
}

/// Returns what is published once an element of a fan-out ran, or `None` when
/// it names no tool to run.
fn elements<'s>(
    transition: usize,
    step: &'s Transition,
    each: &'s ForEach,
    before: &Published<'s>,
) -> Option<Published<'s>> {
    let label = step.label.as_ref().map(text);
    Published::any(fan_out_tools(step, each).into_iter().map(|(_, tool)| {
        let mut after = before.clone();
        for name in [Some(tool), label].into_iter().flatten() {
            after.publish(name, Source::Step { transition, tool });
        }
        after
    }))
}

/// Publishes a fan-out's join label.
fn publish_join<'s>(published: &mut Published<'s>, transition: usize, each: &'s ForEach) {
    let label = each
        .join
        .as_ref()
        .and_then(|join| join.value.label.as_ref());
    if let Some(label) = label {
        published.publish(&label.value, Source::Join { transition });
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
            let sources = written.sources.get(label).cloned();
            assert_eq!(published.sources(label), sources, "{case}: {label}");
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
        met.publish("a", step(1));
        met.publish("b", step(4));
        reads_as_written(&met, "a chain after the paths met");
        assert_eq!(
            met.sources("a"),
            Some(BTreeMap::from([(Source::Outside, false), (step(1), true)])),
            "a step published again is the newest"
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
        assert_eq!(
            shared.sources("a").map(|sources| sources.len()),
            Some(200_000)
        );
    }
}

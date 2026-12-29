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

//! R-MACH-009: each `$from` selector read against the steps that come before
//! it on every path, as [`super::reach`] follows them and [`super::messages`]
//! types them.
//!
//! A selector is read where its tool runs, so a tool is judged once for each
//! transition that runs it, and one that no transition runs is not judged. Its
//! findings stand at the selector: one for each of the statement's faults,
//! however many transitions and profiles meet it.
//!
//! Readings the statement leaves open, as agent-kernel takes them
//! (srd023-the-run R2.5): a selector without a signal is not held against the
//! message of a signal that says a step failed, and a transition no path takes
//! is held to its labels and signals alone. A machine that lacks a template, or
//! a closure that lacks a document, is left unchecked (srd018-the-verdict
//! R1.5).

use std::collections::BTreeSet;

use crate::finding::{Finding, Statement};
use crate::model::{
    Body, DocumentSet, ForEach, Located, Machine, Part, Selector, Transition, join, parent,
};

use super::closure::{Closure, Types};
use super::index::Index;
use super::messages::{Messages, REQUEST};
use super::reach::{Kept, Published, Reach, Source, fan_out_tools, tools};
use super::reads::{ToolRead, reads as tool_reads};

/// The machine's keyname for the labels that whoever runs it publishes.
const EXTERNAL_LABELS: &str = "external_labels";

/// An endpoint's keyname for the machine that answers its requests.
const MACHINE_REQUEST: &str = "machine_request";

/// The four faults the statement names.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fault {
    Label,
    Signal,
    Path,
    Skipped,
}

/// Checks the selectors of each profile's machine and of the tools it runs.
pub(super) fn reads(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    let mut seen = BTreeSet::new();
    for closure in index.closures() {
        let Some((document, machine)) = closure.machine else {
            continue;
        };
        let Some(facts) = index.facts(document) else {
            continue;
        };
        if facts.partial || closure.partial {
            continue;
        }
        let types = Types::of(&closure.units);
        let seeds = seeds(set, closure, machine);
        let reach = Reach::new(closure, facts, &seeds, followed(closure, machine));
        let messages = Messages {
            closure,
            facts,
            types: &types,
            reach: &reach,
            found: Kept::default(),
        };
        let judge = Judge {
            messages,
            anywhere: reach.anywhere(&seeds),
        };
        for (at, fault, message) in judge.machine(machine) {
            // Two uses of a fragment may put two selectors in one place.
            let place = (at.file.clone(), at.node.clone(), at.value.to_string());
            if seen.insert((place, fault)) {
                findings.push(at.finding(Statement::Mach009, message));
            }
        }
    }
    findings
}

/// Returns the labels that some read of the machine, or of a tool in its
/// closure, reads: the labels whose paths the reach follows.
fn followed(closure: &Closure<'_>, machine: &Machine) -> BTreeSet<String> {
    let tools = closure.tools.values();
    let reads = tools.flat_map(|tool| tool_reads(closure, &tool.value));
    let mut followed: BTreeSet<String> = reads.map(|read| read.selector.value.label).collect();
    for transition in &machine.transitions {
        let Some(each) = &transition.value.for_each else {
            continue;
        };
        let selectors = [&each.value.items, &each.value.body].into_iter().flatten();
        followed.extend(selectors.map(|selector| selector.value.label.clone()));
    }
    followed
}

/// Returns the labels that are published before a run's first step: the
/// machine's external ones, and that of its request when an endpoint runs it.
fn seeds<'s>(set: &'s DocumentSet, closure: &Closure<'s>, machine: &'s Machine) -> Vec<&'s str> {
    let external = machine
        .other
        .iter()
        .filter(|(name, _)| name.value == EXTERNAL_LABELS);
    let mut seeds: Vec<&str> = external
        .flat_map(|(_, labels)| labels.value.items())
        .filter_map(|label| label.value.text())
        .collect();
    let answers = set.documents().any(|document| {
        let Body::Rest(definition) = &set.assembled(document).body else {
            return false;
        };
        let servers = definition.servers.iter();
        let mut endpoints = servers.flat_map(|server| &server.value.endpoints);
        endpoints.any(|endpoint| {
            let mut keys = endpoint.value.other.iter();
            let request = keys.find(|(name, _)| name.value == MACHINE_REQUEST);
            let profile = request.and_then(|(_, request)| request.value.get("profile"));
            let profile = profile.and_then(|at| at.value.text());
            profile.is_some_and(|at| join(parent(&document.file), at) == closure.profile.file)
        })
    });
    if answers {
        seeds.push(REQUEST);
    }
    seeds
}

/// A finding of one read: where, which fault, and its message.
type Found = (Located<Selector>, Fault, String);

/// Judges one machine's reads.
struct Judge<'s> {
    messages: Messages<'s>,
    /// What the machine publishes anywhere, for a transition no path takes.
    anywhere: Published<'s>,
}

/// What reads at one place, and what is published there.
struct Site<'p, 's> {
    step: &'s Transition,
    /// The tool that reads, or `None` for the machine's own selector.
    tool: Option<&'s str>,
    published: &'p Published<'s>,
    reached: bool,
}

impl<'s> Judge<'s> {
    fn machine(&self, machine: &'s Machine) -> Vec<Found> {
        let mut found = Vec::new();
        for (index, transition) in machine.transitions.iter().enumerate() {
            let step = &transition.value;
            let before = self.messages.reach.before(index);
            let published = before.unwrap_or(&self.anywhere);
            let mut site = Site {
                step,
                tool: None,
                published,
                reached: before.is_some(),
            };
            if let Some(each) = &step.for_each {
                let each = &each.value;
                found.extend(self.own(&site, each.items.as_ref()));
                for (row, tool) in fan_out_tools(step, each) {
                    let bound = bound(self.messages.reach, published, index, row, each);
                    let mut site = Site {
                        published: &bound,
                        ..site
                    };
                    found.extend(self.own(&site, each.body.as_ref()));
                    site.tool = Some(tool);
                    found.extend(self.tool(&site));
                }
                continue;
            }
            for tool in tools(self.messages.closure, self.messages.facts, step) {
                site.tool = Some(tool);
                found.extend(self.tool(&site));
            }
        }
        found
    }

    /// Judges a selector the machine itself holds.
    fn own(&self, site: &Site<'_, 's>, selector: Option<&Located<Selector>>) -> Vec<Found> {
        let read = selector.map(|selector| ToolRead {
            selector: selector.clone(),
            optional: false,
        });
        read.iter().flat_map(|read| self.read(site, read)).collect()
    }

    /// Judges the selectors the tool holds that runs here. One that runs behind
    /// a channel reads its own steps there.
    fn tool(&self, site: &Site<'_, 's>) -> Vec<Found> {
        let closure = self.messages.closure;
        let local = site.tool.filter(|name| !closure.networked.contains(name));
        let Some(tool) = local.and_then(|name| closure.tools.get(name)) else {
            return Vec::new();
        };
        let reads = tool_reads(closure, &tool.value);
        reads
            .iter()
            .flat_map(|read| self.read(site, read))
            .collect()
    }

    fn read(&self, site: &Site<'_, 's>, read: &ToolRead) -> Vec<Found> {
        let selector = &read.selector.value;
        let (label, place) = (&selector.label, site.place());
        let fault = |fault, message| vec![(read.selector.clone(), fault, message)];
        let reach = self.messages.reach;
        debug_assert!(reach.follows(label), "no read was found for `{label}`");
        let Some(newest) = site.published.newest(label) else {
            let message = format!(
                "no step on a path to {place} publishes `{label}`, which {} reads with `{selector}`",
                site.reader()
            );
            return fault(Fault::Label, message);
        };
        if let Some(signal) = &selector.signal {
            let ends = |source: Source<'s>| self.messages.ends(label, source).emits(signal);
            // An older step is looked for only where no newest one ends so.
            let older = || self.messages.older(site.published, label, signal, 0, ends);
            if !newest.iter().any(|source| ends(*source)) && older().is_empty() {
                let message = format!(
                    "no step that publishes `{label}` ends with `{signal}`, which {} reads with \
                     `{selector}` in {place}",
                    site.reader()
                );
                return fault(Fault::Signal, message);
            }
        }
        let mut found = Vec::new();
        if site.reached && !read.optional && !site.published.always(label) {
            let message = format!(
                "some path to {place} does not publish `{label}`, which {} needs for `{selector}`",
                site.reader()
            );
            found.extend(fault(Fault::Skipped, message));
        }
        if let Some((step, signal)) = self.lacks(site, selector) {
            let message = format!(
                "the message of {step} with `{signal}` has no `{}`, which {} reads with \
                 `{selector}` in {place}",
                selector.path.join("."),
                site.reader()
            );
            found.extend(fault(Fault::Path, message));
        }
        found
    }

    /// Returns a message that the selector may read and that lacks its path,
    /// as the step that ends with it and its signal.
    fn lacks(&self, site: &Site<'_, 's>, selector: &Selector) -> Option<(String, &'s str)> {
        let Part::Field(path) = selector.part() else {
            return None;
        };
        if !site.reached {
            return None;
        }
        let messages = self.messages.found(site.published, selector);
        let (source, message) = messages
            .into_iter()
            .find(|(_, message)| message.form.at(self.messages.types, path).is_none())?;
        let step = match source {
            Source::Step { tool, .. } => format!("`{tool}`"),
            Source::Join { .. } => "the join".to_owned(),
            Source::Item { .. } => "an element".to_owned(),
            Source::Outside | Source::Unrun { .. } => format!("`{}`", selector.label),
        };
        Some((step, message.signal))
    }
}

impl Site<'_, '_> {
    fn place(&self) -> String {
        format!(
            "`{}` on `{}`",
            self.step.state.value, self.step.signal.value
        )
    }

    fn reader(&self) -> String {
        self.tool
            .map_or_else(|| "`for_each`".to_owned(), |tool| format!("`{tool}`"))
    }
}

/// Returns what a fan-out's action reads from: what was published before, and
/// the element under its own label.
fn bound<'s>(
    reach: &Reach<'s>,
    before: &Published<'s>,
    transition: usize,
    row: Option<usize>,
    each: &'s ForEach,
) -> Published<'s> {
    let mut bound = before.clone();
    if let Some(binding) = &each.binding
        && reach.follows(&binding.value)
    {
        bound.publish(&binding.value, Source::Item { transition, row });
    }
    bound
}

#[cfg(test)]
mod tests {
    use super::Index;
    use crate::finding::{Finding, Statement};
    use crate::model::gather;

    const PROFILE: &str = "kind: agent-profile\nschema_version: 1\nname: p\nmachine: m.yaml\n\
                           tools: [t.yaml]\ntool_declarations: [d.yaml]\n\
                           rest_definitions: [r.yaml]\n";

    const TYPES: &str = "kind: tool-declaration\nschema_version: 1\nunit: types\ntypes:
  - {name: X, schema: {type: object, properties: {x: {type: string}, o: {type: object, properties: {p: {type: string}}}, free: {type: object}}}}
  - {name: Y, schema: {type: object, properties: {y: {type: string}, x: {$type: types.Word}}}}
  - {name: Word, schema: {type: string}}
  - {name: Named, schema: {$type: types.X}}
  - {name: List, schema: {type: object, properties: {of: {type: array, items: {$type: types.Either}}, words: {type: array, items: {type: string}}, again: {type: array, items: {$type: types.Again}}, ping: {type: array, items: {$type: types.Ping}}}}}
  - {name: One, schema: {type: object, properties: {kind: {type: string, enum: [one]}, n: {type: string}, a: {type: string}, next: {$type: types.Either}}}}
  - {name: Two, schema: {type: object, properties: {kind: {type: string, enum: [two]}, n: {type: string}, b: {type: string}, next: {$type: types.Either}}}}
  - {name: Either, schema: {oneOf: [{$type: types.One}, {$type: types.Two}], discriminator: kind}}
  - {name: Again, schema: {oneOf: [{$type: types.One}, {$type: types.Again}], discriminator: kind}}
  - {name: Ping, schema: {oneOf: [{$type: types.One}, {$type: types.Pong}], discriminator: kind}}
  - {name: Pong, schema: {oneOf: [{$type: types.Ping}, {$type: types.Two}], discriminator: kind}}
";

    /// The tools every machine here may run, and the place of `read`.
    const TOOLS: &str = "kind: tool-declaration\nschema_version: 1\nunit: d\nimports: [types.yaml]\ntools:
  - {name: x, type: exec, binary: x, visibility: internal, signature: {input: builtin.Message, emits: [{signal: Ok, message: builtin.Message<types.X>}, {signal: ToolFailed, message: builtin.Message<builtin.Text>}]}}
  - {name: y, type: exec, binary: y, visibility: internal, signature: {input: builtin.Message, emits: [{signal: Ok, message: builtin.Message<types.Y>}]}}
  - {name: xy, type: exec, binary: xy, visibility: internal, signature: {input: builtin.Message, emits: [{signal: Ok, message: builtin.Message<types.Named>}, {signal: Other, message: builtin.Message<types.Y>}, {signal: LoadFailed, message: builtin.Message<types.List>}, {signal: Gone, message: builtin.Message}]}}
  - {name: list, type: exec, binary: list, visibility: internal, signature: {input: builtin.Message, emits: [{signal: Ok, message: builtin.Message<types.List>}]}}
  - {name: say, type: exec, binary: say, visibility: internal, signature: {input: builtin.Message, emits: [{signal: Ok, message: builtin.Message<builtin.Text>}]}}
  - {name: wait, type: exec, binary: wait, visibility: internal, signature: {input: builtin.Message, emits: [{signal: Ok, message: builtin.Message<builtin.Empty>}]}}
  - {name: note, type: exec, binary: note, signature: {input: builtin.Message, emits: [{signal: Ok, message: builtin.Message<types.Y>}]}}
  - {name: get, type: builtin, init: rest_client_invoke, config: {rest_ref: hub, operation: issue}}
";

    const REST: &str = "kind: rest-definition\nschema_version: 1\nrest:
  version: 1
  clients:
    hub:
      base_url: https://hub.example
      operations:
        issue:
          method: GET
          path: /issues/{n}
          params: {n: {type: string}, input_mapping: {n: PARAMETER}, carry_forward: [n]}
          response: {output: {title: body.title}}
          success: {status: [200], signal: Ok}
";

    /// How the messages of the four faults begin.
    const FAULTS: [(&str, &str); 4] = [
        ("no step on a path", "label"),
        ("no step that publishes", "signal"),
        ("the message of", "path"),
        ("some path to", "skipped"),
    ];

    const NONE: [&str; 0] = [];

    /// What a `for_each` carries here beside its items. Its join is at `J`.
    const JOIN: &str = "mode: sequential, failure: fail_fast, continue_on: [Ok], \
                        abort_on: [CommandError], join: {next: J, label: all, signals: \
                        {all_success: All, failed: Bad, empty: None}}";

    /// The findings of a machine whose `transitions` run `read`, declared by
    /// its fields, with `head` as the machine's other keys. `JOIN` stands for
    /// the one above, and `parameter` is what the REST operation is given.
    fn findings(head: &str, read: &str, parameter: &str, transitions: &[&str]) -> Vec<Finding> {
        let transitions = transitions.join("}\n  - {").replace("JOIN", JOIN);
        let machine = format!(
            "kind: machine\nschema_version: 1\nname: m\ninitial_state: A\nterminal_states: [Z]\n\
             states: [A, B, C, D, E, J, {{name: Z, run_status: succeeded}}]\n{head}\
             transitions:\n  - {{{transitions}}}\n"
        );
        let read = format!(
            "{TOOLS}  - {{name: read, {read}, visibility: internal, signature: {{input: builtin.Message, \
             emits: [{{signal: Ok, message: builtin.Message<builtin.Text>}}]}}}}\n"
        );
        let selection = "kind: tool-selection\nschema_version: 1\n\
                         tools: [x, y, xy, list, say, wait, note, get, read]\n";
        let rest = REST.replace("PARAMETER", parameter);
        let files = [
            ("p.yaml", PROFILE),
            ("m.yaml", &machine),
            ("t.yaml", selection),
            ("d.yaml", &read),
            ("types.yaml", TYPES),
            ("r.yaml", &rest),
        ];
        let set = gather("p.yaml", &files);
        assert_eq!(set.unresolved(), Vec::<&crate::model::Reference>::new());
        super::reads(&Index::new(&set))
    }

    /// A program with one `argv` entry, which holds `entry` too.
    fn program(entry: &str) -> String {
        format!("type: exec, binary: echo, argv: [{{field: f, {entry}}}]")
    }

    /// The faults of a program that reads `selector`, which begins with a `?`
    /// when the read is optional.
    fn faults(selector: &str, transitions: &[&str]) -> Vec<&'static str> {
        faults_under("", selector, transitions)
    }

    fn faults_under(head: &str, selector: &str, transitions: &[&str]) -> Vec<&'static str> {
        let (source, optional) = match selector.strip_prefix('?') {
            Some(source) => (source, "optional: true, "),
            None => (selector, ""),
        };
        let read = program(&format!("{optional}source: \"{source}\""));
        let found = findings(head, &read, "a", transitions);
        let fault = |finding: &Finding| {
            let named = |(start, _): &&(&str, _)| finding.message().starts_with(start);
            FAULTS.iter().find(named).expect("a fault is named").1
        };
        found.iter().map(fault).collect()
    }

    #[test]
    fn each_fault_is_found_once_at_its_selector() {
        // `read` runs twice, and is found wrong twice.
        let machine = [
            "state: A, signal: Seed, next: B, action: xy, label: l",
            "state: B, signal: Ok, next: C, action: read",
            "state: B, signal: Other, next: B, action: x, label: some",
            "state: C, signal: Ok, next: D, action: read",
            "state: D, signal: Ok, next: E, action: y, label: late",
        ];
        let cases = [
            (
                "$from(late).y",
                "no step on a path to `B` on `Ok` publishes `late`, which `read` reads with \
                 `$from(late).y`",
            ),
            (
                "$from(l:Never).x",
                "no step that publishes `l` ends with `Never`, which `read` reads with \
                 `$from(l:Never).x` in `B` on `Ok`",
            ),
            (
                "$from(l).o.p",
                "the message of `xy` with `Other` has no `o.p`, which `read` reads with \
                 `$from(l).o.p` in `B` on `Ok`",
            ),
            (
                "$from(some).x",
                "some path to `B` on `Ok` does not publish `some`, which `read` needs for \
                 `$from(some).x`",
            ),
        ];
        for (selector, message) in cases {
            let read = program(&format!("source: {selector}"));
            let found = findings("", &read, "a", &machine);
            let [finding] = found.as_slice() else {
                panic!("{selector}: {found:?}");
            };
            assert_eq!(finding.statement(), Statement::Mach009);
            assert_eq!((finding.message(), finding.file()), (message, "d.yaml"));
            assert_eq!(finding.node().to_string(), "/tools/8/argv/0/source");
            let (start, end) = (finding.span().start(), finding.span().end());
            assert_eq!(end.column() - start.column(), selector.len());
        }
    }

    #[test]
    fn a_selector_is_read_wherever_a_tool_or_the_machine_holds_one() {
        let run = ["state: A, signal: Seed, next: B, action: read"];
        let of =
            |init: &str, config: &str| format!("type: builtin, init: {init}, config: {config}");
        let cases: [(String, &[&str]); 9] = [
            (
                program("source: $from(no).a}, {field: g, default: $from(no).a, flag: $from(no).a"),
                &["/tools/8/argv/0/source"],
            ),
            (
                "type: exec, binary: cat, args: [$from(no).a], dir: $from(no).a, \
                 stdin_source: $from(no).a"
                    .to_owned(),
                &["/tools/8/stdin_source"],
            ),
            (
                of(
                    "compose",
                    "{signal: Ok, template: $from(no).a, inputs: {i: $from(no).a, j: $from(no).b}, \
                     fallbacks: {j: $from(no).a}}",
                ),
                &["/tools/8/config/inputs/i", "/tools/8/config/inputs/j"],
            ),
            (
                of("value_predicate", "{left: $from(no).a, right: $from(no).b}"),
                &["/tools/8/config/left", "/tools/8/config/right"],
            ),
            (
                of(
                    "self_invoke",
                    "{seed: {parameters: {p: $from(no).a, q: 'a $from(no).a'}}}",
                ),
                &["/tools/8/config/seed/parameters/p"],
            ),
            (
                of(
                    "self_invoke",
                    "{profile: c.yaml, request_from: $from(no).a}",
                ),
                &["/tools/8/config/request_from"],
            ),
            (
                of("any", "{list: [$.a, {deep: $from(no).a}]}"),
                &["/tools/8/config/list/1/deep"],
            ),
            // What is no selector is refused where it is read.
            (of("any", "{value: $from(no}"), &[]),
            (of("any", "{value: $from(no)}"), &[]),
        ];
        for (read, want) in cases {
            let found = findings("", &read, "a", &run);
            let nodes: Vec<String> = found.iter().map(|at| at.node().to_string()).collect();
            assert_eq!(nodes, want, "{read}");
        }

        let get = ["state: A, signal: Seed, next: B, action: get"];
        let mapped = "$from(no).a}, query: {q: $from(no).b";
        let found = findings("", &program("source: $from(no).a"), mapped, &get);
        let nodes: Vec<String> = found.iter().map(|at| at.node().to_string()).collect();
        let parameter = "/rest/clients/hub/operations/issue/params/input_mapping/n";
        assert_eq!(
            (found[0].file(), nodes.as_slice()),
            ("r.yaml", &[parameter.to_owned()][..])
        );

        let each = ["state: A, signal: Seed, next: J, action: say, \
             for_each: {items: $from(no).a, as: it, body: $from(it).a, JOIN}"];
        let found = findings("", &program("source: $from(no).a"), "a", &each);
        let nodes: Vec<String> = found.iter().map(|at| at.node().to_string()).collect();
        assert_eq!(
            nodes,
            ["/transitions/0/for_each/items"],
            "and `read` runs nowhere"
        );
    }

    #[test]
    fn an_optional_read_is_refused_only_when_no_path_publishes_its_label() {
        let some = [
            "state: A, signal: Seed, next: B, action: xy",
            "state: B, signal: Ok, next: C, action: x, label: l",
            "state: B, signal: Other, next: C, action: y, label: m",
            "state: C, signal: Ok, next: D, action: read",
        ];
        assert_eq!(faults("$from(l).x", &some), ["skipped"]);
        assert_eq!(faults("?$from(l).x", &some), NONE);
        assert_eq!(faults("?$from(no).x", &some), ["label"]);
        let compose = |fallbacks: &str| {
            let config =
                format!("{{template: t, inputs: {{i: $from(l).x}}, fallbacks: {fallbacks}}}");
            let read = format!("type: builtin, init: compose, config: {config}");
            findings("", &read, "a", &some).len()
        };
        assert_eq!(compose("{i: ''}"), 0);
        assert_eq!(compose("{j: ''}"), 1);
    }

    #[test]
    fn a_label_counts_on_the_paths_that_fire_the_read() {
        // The step that leaves `Other` is the only one before `read`.
        let fired = [
            "state: A, signal: Seed, next: B, action: xy",
            "state: B, signal: Ok, next: C, action: y, label: l",
            "state: B, signal: Gone, next: C, action: xy, label: m",
            "state: C, signal: Other, next: D, action: read",
        ];
        assert_eq!(faults("$from(m:Ok).x", &fired), NONE);
        assert_eq!(faults("?$from(l).x", &fired), ["label"]);
        // A step answers to its tool's name too, with a label or without one.
        assert_eq!(faults("$from(xy:Other).y", &fired), NONE);
        // The first round of a loop comes without what the round publishes.
        let round = [
            "state: A, signal: Seed, next: B, action: x, label: l",
            "state: B, signal: Ok, next: C, action: read, label: r",
            "state: C, signal: Ok, next: B, action: x, label: later",
        ];
        assert_eq!(faults("$from(later).x", &round), ["skipped"]);
        assert_eq!(faults("$from(r).$", &round), ["skipped"]);
        assert_eq!(faults("?$from(later).x", &round), NONE);
        // Nothing else runs `read`, so nothing publishes it before it runs.
        assert_eq!(faults("?$from(read).$", &round[..2]), ["label"]);
    }

    #[test]
    fn the_engine_may_end_any_step_and_a_run_that_has_none() {
        let failing = [
            "state: A, signal: Seed, next: B, action: x, label: l",
            "state: A, signal: BudgetExhausted, next: C, action: read",
            "state: B, signal: CommandError, next: C, action: read",
        ];
        assert_eq!(faults("$from(l:CommandError).$", &failing[..1]), NONE);
        assert_eq!(faults("$from(l:CommandError).$", &failing), ["label"]);
        let after = [failing[0], failing[2]];
        assert_eq!(faults("$from(l:CommandError).$", &after), NONE);
        assert_eq!(faults("$from(l:CommandError).x", &after), ["path"]);
        assert_eq!(faults("$from(l:BudgetExhausted).$", &after), ["signal"]);
        let received = [
            "state: A, signal: Seed, next: B, action: x, label: l",
            "state: B, signal: MailReceived, next: C, action: read",
        ];
        assert_eq!(faults("$from(l).x", &received), NONE);
    }

    #[test]
    fn a_suspended_run_goes_on_with_what_it_had() {
        let resumed = [
            "state: A, signal: Seed, next: B, action: x, label: l",
            "state: B, signal: AwaitApproval, next: C",
            "state: C, signal: Approved, next: D, action: read",
        ];
        let head = "resume_signal: Approved\n";
        assert_eq!(faults_under(head, "$from(l).x", &resumed), NONE);
        assert_eq!(faults_under(head, "$from(no).x", &resumed), ["label"]);
    }

    #[test]
    fn what_starts_a_run_publishes_its_labels() {
        let run = ["state: A, signal: Seed, next: B, action: read"];
        assert_eq!(faults("$from(seed).n", &run), ["label"]);
        let seeds = "external_labels: [seed, given]\n";
        assert_eq!(faults_under(seeds, "$from(seed).any.thing", &run), NONE);
        assert_eq!(faults_under(seeds, "$from(seed:Seed).n", &run), NONE);
        assert_eq!(faults_under(seeds, "$from(seed:Ok).n", &run), ["signal"]);
        assert_eq!(faults_under(seeds, "$from(given:Any).n", &run), NONE);
    }

    #[test]
    fn the_machine_behind_an_endpoint_has_its_request() {
        let machine = "kind: machine\nschema_version: 1\nname: m\ninitial_state: A\n\
                       states: [A, B]\ntransitions:\n  \
                       - {state: A, signal: Seed, next: B, action: read}\n";
        let read = program("source: $from(seed).n");
        let read = format!(
            "kind: tool-declaration\nschema_version: 1\nunit: d\ntools: [{{name: read, {read}, \
             signature: {{input: builtin.Message, emits: []}}}}]\n"
        );
        let selection = "kind: tool-selection\nschema_version: 1\ntools: [read]\n";
        let serving = PROFILE.replace("r.yaml", "serve/r.yaml");
        let rest = |profile: &str| {
            format!(
                "kind: rest-definition\nschema_version: 1\nrest: {{version: 1, servers: {{desk: \
                 {{endpoints: {{ask: {{binding: machine_request, machine_request: \
                 {{profile: {profile}}}}}}}}}}}}}\n"
            )
        };
        for (profile, count) in [("../p.yaml", 0), ("../other.yaml", 1)] {
            let rest = rest(profile);
            let files = [
                ("p.yaml", serving.as_str()),
                ("m.yaml", machine),
                ("t.yaml", selection),
                ("d.yaml", &read),
                ("serve/r.yaml", &rest),
            ];
            assert_eq!(
                super::reads(&Index::new(&gather("p.yaml", &files))).len(),
                count,
                "{profile}"
            );
        }
    }

    #[test]
    fn a_path_is_held_against_the_messages_it_may_read() {
        let after = |tool: &str| {
            [
                format!("state: A, signal: Seed, next: B, action: {tool}, label: l"),
                "state: B, signal: Ok, next: C, action: read".to_owned(),
            ]
        };
        let cases: [(&str, &str, &[&str]); 27] = [
            ("x", "$from(l).x", &[]),
            ("x", "$from(l).body.x", &[]),
            ("x", "$from(l).y", &["path"]),
            ("x", "$from(l).x.y", &["path"]),
            ("x", "?$from(l).y", &["path"]),
            ("x", "$from(l).$", &[]),
            ("x", "$from(l).source", &[]),
            ("x", "$from(l).request_id", &[]),
            // An object without a field list is open (R-TOOL-003).
            ("x", "$from(l).free.any.thing", &[]),
            // A message that says a step failed is held only by its signal.
            ("x", "$from(l:ToolFailed).$", &[]),
            ("x", "$from(l:ToolFailed).x", &["path"]),
            ("xy", "$from(l).x", &[]),
            ("xy", "$from(l).y", &["path"]),
            ("xy", "$from(l:Other).y", &[]),
            ("xy", "$from(l:Ok).y", &["path"]),
            ("xy", "$from(l:LoadFailed).words", &[]),
            ("xy", "$from(l:Gone).x", &["path"]),
            // A text may be that of an object, unless the read is of a signal.
            ("say", "$from(l).any", &[]),
            ("say", "$from(l:Ok).any", &["path"]),
            ("wait", "$from(l).any", &["path"]),
            ("list", "$from(l).words.0", &[]),
            ("list", "$from(l).words.first", &["path"]),
            ("list", "$from(l).words.0.x", &["path"]),
            // Each variant of a union holds the path, or some message lacks it.
            ("list", "$from(l).of.1.n", &[]),
            ("list", "$from(l).of.1.a", &["path"]),
            ("get", "$from(l).mapped.title", &[]),
            ("get", "$from(l).mapped.body", &["path"]),
        ];
        for (tool, selector, want) in cases {
            let after = after(tool);
            let after: Vec<&str> = after.iter().map(String::as_str).collect();
            assert_eq!(faults(selector, &after), want, "{selector} of {tool}");
        }
    }

    #[test]
    fn a_type_that_leads_back_to_itself_is_followed_as_far_as_the_path() {
        let list = "state: A, signal: Seed, next: B, action: list, label: l";
        let after = [list, "state: B, signal: Ok, next: C, action: read"];
        // Each `next` is either of two types, and each of those has a `next`.
        let far = format!("$from(l).of.0{}", ".next".repeat(10_000));
        assert_eq!(faults(&format!("{far}.n"), &after), NONE);
        assert_eq!(faults(&format!("{far}.a"), &after), ["path"]);
        // A union that is its own variant, and two that are each other's.
        for union in ["again", "ping"] {
            let read = |path: &str| faults(&format!("$from(l).{union}.0.{path}"), &after);
            assert_eq!(read("n"), NONE, "{union}");
            assert_eq!(read("no"), ["path"], "{union}");
            let each = format!(
                "state: B, signal: Ok, next: J, action: read, \
                 for_each: {{items: $from(l).{union}, as: it, JOIN}}"
            );
            assert_eq!(faults("$from(it).n", &[list, &each]), NONE, "{union}");
            let row = format!(
                "state: B, signal: Ok, next: J, for_each: {{items: $from(l).{union}, as: it, \
                 dispatch: {{field: kind, actions: {{one: read}}}}, JOIN}}"
            );
            assert_eq!(faults("$from(it).a", &[list, &row]), NONE, "{union}");
        }
    }

    #[test]
    fn a_path_is_held_against_the_newest_steps_of_its_label() {
        let again = [
            "state: A, signal: Seed, next: B, action: x, label: l",
            "state: B, signal: Ok, next: C, action: y, label: l",
            "state: C, signal: Ok, next: D, action: read",
        ];
        assert_eq!(faults("$from(l).y", &again), NONE);
        assert_eq!(faults("$from(l).o.p", &again), ["path"]);
        // The newest step with the signal is the first one then.
        assert_eq!(faults("$from(l:ToolFailed).$", &again), NONE);
        let either = [
            "state: A, signal: Seed, next: B, action: xy",
            "state: B, signal: Ok, next: C, action: x, label: l",
            "state: B, signal: Other, next: C, action: y, label: l",
            "state: C, signal: Ok, next: D, action: read",
        ];
        assert_eq!(faults("$from(l).x", &either), NONE);
        assert_eq!(faults("$from(l).y", &either), ["path"]);
    }

    #[test]
    fn a_read_with_a_signal_finds_an_older_step() {
        // The newest step of `l` is `y`, which ends with `Ok` alone, so a read
        // of `Other` is held against the older step of `xy`.
        let machine = [
            "state: A, signal: Seed, next: B, action: xy, label: l",
            "state: B, signal: Ok, next: C, action: y, label: l",
            "state: C, signal: Ok, next: D, action: read",
        ];
        let cases: [(&str, Option<&str>); 4] = [
            ("$from(l:Other).y", None),
            ("$from(l:Ok).x", None),
            (
                "$from(l:Other).o.p",
                Some(
                    "the message of `xy` with `Other` has no `o.p`, which `read` reads with \
                     `$from(l:Other).o.p` in `C` on `Ok`",
                ),
            ),
            (
                "$from(l:Never).x",
                Some(
                    "no step that publishes `l` ends with `Never`, which `read` reads with \
                     `$from(l:Never).x` in `C` on `Ok`",
                ),
            ),
        ];
        for (selector, want) in cases {
            let read = program(&format!("source: \"{selector}\""));
            let found = findings("", &read, "a", &machine);
            let messages: Vec<&str> = found.iter().map(Finding::message).collect();
            assert_eq!(messages, want.into_iter().collect::<Vec<_>>(), "{selector}");
        }
    }

    #[test]
    fn a_fan_out_publishes_its_item_to_its_action_and_its_join_after_it() {
        let each = |selector: &str, action: &str, items: &str| {
            let fan_out = format!(
                "state: B, signal: Ok, next: J, label: each, action: {action}, \
                 for_each: {{items: {items}, as: it, JOIN}}"
            );
            let machine = [
                "state: A, signal: Seed, next: B, action: list, label: l",
                &fan_out,
                "state: J, signal: All, next: C, action: read",
            ];
            faults(selector, &machine)
        };
        let of = "$from(l).of";
        let cases: [(&str, &str, &str, &[&str]); 16] = [
            ("$from(it).n", "read", of, &["label"]),
            ("$from(all).items.0.input.n", "say", of, &[]),
            ("$from(all:All).failed", "say", of, &[]),
            ("$from(all).items.0.result.output", "say", of, &[]),
            ("$from(all).items.0.input.a", "say", of, &["path"]),
            ("$from(all).items.0.output", "say", of, &["path"]),
            ("$from(all).items.n", "say", of, &["path"]),
            ("$from(all:Ok).items", "say", of, &["signal"]),
            ("$from(it).n", "say", of, &["label"]),
            ("$from(each).any", "say", of, &[]),
            ("$from(say:Ok).$", "say", of, &[]),
            ("$from(l).words", "say", "$from(l).none", &["path"]),
            ("$from(all).items.0.input", "say", "$from(l).words", &[]),
            (
                "$from(all).items.0.input.value",
                "say",
                "$from(l).words",
                &["path"],
            ),
            (
                "$from(all).items.0.input.any",
                "say",
                "$from(all).items",
                &["label"],
            ),
            ("?$from(each).$", "read", of, &["label"]),
        ];
        for (selector, action, items, want) in cases {
            assert_eq!(
                each(selector, action, items),
                want,
                "{selector} {action} {items}"
            );
        }

        let inside = |selector: &str, items: &str| {
            let fan_out = format!(
                "state: B, signal: Ok, next: J, label: each, action: read, \
                 for_each: {{items: {items}, as: it, body: $from(it).{}, JOIN}}",
                if items == of { "n" } else { "value" }
            );
            faults(
                selector,
                &[
                    "state: A, signal: Seed, next: B, action: list, label: l",
                    &fan_out,
                ],
            )
        };
        assert_eq!(inside("$from(it).n", of), NONE);
        assert_eq!(inside("$from(it:Seed).kind", of), NONE);
        assert_eq!(inside("$from(it:Ok).kind", of), ["signal"]);
        assert_eq!(inside("$from(it).a", of), ["path"]);
        assert_eq!(inside("$from(it).value", "$from(l).words"), NONE);
        assert_eq!(inside("$from(it).n", "$from(l).words"), ["path"]);
        assert_eq!(inside("?$from(all).$", of), ["label"]);
        assert_eq!(inside("?$from(each).$", of), ["label"]);
    }

    #[test]
    fn a_fan_out_over_nothing_has_run_no_element() {
        let joined = |next: &str, state: &str, signal: &str, selector: &str| {
            let fan_out = format!(
                "state: B, signal: Ok, next: {next}, label: each, action: say, \
                 for_each: {{items: $from(l).of, as: it, JOIN}}"
            );
            let read = format!("state: {state}, signal: {signal}, next: C, action: read");
            let list = "state: A, signal: Seed, next: B, action: list, label: l";
            faults(selector, &[list, &fan_out, &read])
        };
        assert_eq!(joined("J", "J", "None", "$from(all).items"), NONE);
        assert_eq!(joined("J", "J", "None", "?$from(each).$"), ["label"]);
        assert_eq!(joined("J", "J", "Bad", "$from(each).$"), NONE);
        // An array that cannot be read ends the step at its own `next`, where
        // no join ran.
        assert_eq!(joined("D", "D", "CommandError", "$from(each).$"), NONE);
        assert_eq!(joined("D", "D", "CommandError", "$from(all).$"), ["label"]);
        assert_eq!(joined("D", "J", "All", "$from(all).items"), NONE);
        // So does a budget that is spent on an element.
        let spent = "BudgetExhausted";
        assert_eq!(joined("D", "D", spent, "$from(each:Ok).$"), NONE);
        assert_eq!(joined("D", "D", spent, "$from(all).$"), ["label"]);
        assert_eq!(joined("J", "J", "CommandError", "$from(each).$"), NONE);
        assert_eq!(
            joined("J", "J", "CommandError", "$from(say).$"),
            ["skipped"]
        );
        assert_eq!(joined("J", "J", spent, "$from(each).$"), ["skipped"]);
    }

    #[test]
    fn a_row_of_a_dispatch_reads_the_elements_it_runs_for() {
        let rows = |one: &str, two: &str| {
            let fan_out = format!(
                "state: B, signal: Ok, next: J, for_each: {{items: $from(l).of, as: it, \
                 dispatch: {{field: kind, actions: {{one: {one}, two: {two}}}}}, JOIN}}"
            );
            let list = "state: A, signal: Seed, next: B, action: list, label: l";
            let after = "state: J, signal: All, next: C, action: say";
            faults("$from(it).a", &[list, &fan_out, after])
        };
        assert_eq!(rows("read", "say"), NONE);
        assert_eq!(rows("say", "read"), ["path"]);
    }

    #[test]
    fn a_chosen_tool_keeps_the_label_of_its_step() {
        let chosen = |selector: &str, signal: &str| {
            let read = format!("state: C, signal: {signal}, next: D, action: read");
            let machine = [
                "state: A, signal: Seed, next: B, action: say",
                "state: B, signal: Ok, next: C, action: $tool, label: t",
                &read,
            ];
            faults(selector, &machine)
        };
        assert_eq!(chosen("$from(t).y", "Ok"), NONE);
        assert_eq!(chosen("$from(note).y", "Ok"), NONE);
        assert_eq!(chosen("$from(t).no", "Ok"), ["path"]);
        assert_eq!(
            chosen("$from(t:ArgumentsRejected).$", "ArgumentsRejected"),
            NONE
        );
        // Arguments that do not conform run no tool.
        assert_eq!(chosen("?$from(note).y", "ArgumentsRejected"), ["label"]);
    }

    #[test]
    fn a_transition_no_path_takes_is_held_to_its_labels_and_signals() {
        let dead = [
            "state: A, signal: Seed, next: B, action: x, label: l",
            "state: E, signal: Ok, next: C, action: read",
        ];
        assert_eq!(faults("$from(l).no", &dead), NONE);
        assert_eq!(faults("$from(no).x", &dead), ["label"]);
        assert_eq!(faults("$from(l:No).x", &dead), ["signal"]);
    }

    #[test]
    fn a_composed_machine_is_judged_with_its_templates() {
        let template = "kind: machine\nschema_version: 1\nunit: look\nparams: \
                        [{name: of, type: string}]\ninitial_state: In\nterminal_states: [Out]\n\
                        states: [In, On, Out]\ntransitions:\n  \
                        - {state: In, signal: Ok, next: On, action: $param(of), label: $param(of)-it}\n  \
                        - {state: On, signal: Ok, next: Out}\n";
        let machine = |tool: &str| {
            format!(
                "kind: machine\nschema_version: 1\nname: m\ninitial_state: A\n\
                 terminal_states: [Z]\nstates: [A, {{name: Z, run_status: succeeded}}]\n\
                 transitions:\n  - {{state: LookOut, signal: Ok, next: Z}}\ncompose:\n  \
                 - {{template: look.yaml, prefix: Look, args: {{of: {tool}}}, \
                 enter: {{from: A, on: Seed, action: x, label: l}}}}\n"
            )
        };
        let read = |source: &str| {
            format!(
                "{TOOLS}  - {{name: read, {}, signature: {{input: builtin.Message, emits: \
                 [{{signal: Ok, message: builtin.Message<builtin.Text>}}]}}}}\n",
                program(&format!("source: {source}"))
            )
        };
        let selection = "kind: tool-selection\nschema_version: 1\ntools: [x, read]\n";
        let rest = REST.replace("PARAMETER", "a");
        for (source, count) in [
            ("$from(l).x", 0),
            ("$from(read-it).$", 1),
            ("$from(l).y", 1),
        ] {
            let (machine, read) = (machine("read"), read(source));
            let files = [
                ("p.yaml", PROFILE),
                ("m.yaml", &machine),
                ("look.yaml", template),
                ("t.yaml", selection),
                ("d.yaml", &read),
                ("types.yaml", TYPES),
                ("r.yaml", &rest),
            ];
            assert_eq!(
                super::reads(&Index::new(&gather("p.yaml", &files))).len(),
                count,
                "{source}"
            );
            // What a template that cannot be read publishes is not known.
            let lacking: Vec<_> = files
                .into_iter()
                .filter(|(name, _)| *name != "look.yaml")
                .collect();
            assert_eq!(super::reads(&Index::new(&gather("p.yaml", &lacking))), []);
        }
    }
}

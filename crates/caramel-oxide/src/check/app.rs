// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The application rules the model leaves to check: channel ids unique and
//! no channel listed twice (R-APP-002), every channel named declared
//! (R-APP-003), each emitted and consumed (R-APP-004), cycles bounded
//! (R-APP-005), scaled consumers and listeners (R-APP-008, R-APP-017),
//! listeners (R-APP-016), and a channel's schema of kind `channel-schema`
//! (R-APP-011).
//!
//! The emit and consume graph has an edge from each service that emits a
//! channel to each service that consumes it, a request-reply or survey
//! channel's included, with no reverse edge (R-APP-005). Its cycles are found
//! by a depth-first search over the services' own ids (decision 5).
//!
//! A value the model refused is undecided here, not absent: a `budget` it
//! refused still declares a budget, a `pattern` it refused is neither a
//! pattern nor none, and a list it refused may have named any channel. Each
//! check reports nothing that turns on such a value, so a fault is reported
//! once, by the statement whose shape it breaks.

use std::collections::{BTreeMap, BTreeSet};

use crate::finding::{Finding, NodePath, Statement};
use crate::model::{
    Application, Body, Channel, Document, DocumentSet, Kind, Located, Pattern, Service, Target,
};

use super::index::Index;

/// The patterns whose listener keeps state one process holds (R-APP-017).
const SINGLE_LISTENER: [Pattern; 3] = [
    Pattern::RequestReply,
    Pattern::PublishSubscribe,
    Pattern::Survey,
];

/// The keynames of a service's budget and channel lists and of a channel's
/// pattern.
const BUDGET: &str = "budget";
const CONSUMES: &str = "consumes";
const EMITS: &str = "emits";
const LISTENS: &str = "listens";
const PATTERN: &str = "pattern";

/// What a channel's `pattern` says, as far as the model decided it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Declared {
    /// A direct channel, declaring no `pattern`.
    Direct,
    /// A pattern channel.
    Pattern(Pattern),
    /// A channel the application does not declare, or whose `pattern` the
    /// model refused.
    Undecided,
}

/// An application of the set, with its channels by id.
struct App<'s> {
    set: &'s DocumentSet,
    document: &'s Document,
    application: &'s Application,
    channels: BTreeMap<&'s str, &'s Located<Channel>>,
}

impl<'s> App<'s> {
    fn finding(&self, statement: Statement, at: &Located<String>, message: String) -> Finding {
        Finding::new(
            statement,
            &self.document.file,
            at.span,
            at.node.clone(),
            message,
        )
    }

    fn services(&self) -> impl Iterator<Item = &'s Located<Service>> {
        self.application.services.iter()
    }

    /// Whether the model refused the node at `node`, or one beneath it.
    fn refused(&self, node: &NodePath) -> bool {
        self.set.findings().iter().any(|finding| {
            finding.file() == self.document.file && finding.node().steps().starts_with(node.steps())
        })
    }

    /// Returns what the channel's pattern is.
    fn pattern(&self, channel: &str) -> Declared {
        let Some(channel) = self.channels.get(channel) else {
            return Declared::Undecided;
        };
        if self.refused(&channel.node.key(PATTERN)) {
            return Declared::Undecided;
        }
        channel
            .value
            .pattern
            .as_ref()
            .map_or(Declared::Direct, |pattern| Declared::Pattern(pattern.value))
    }

    fn is(&self, channel: &str, pattern: Pattern) -> bool {
        self.pattern(channel) == Declared::Pattern(pattern)
    }
}

fn applications(set: &DocumentSet) -> Vec<App<'_>> {
    set.documents()
        .filter_map(|document| match &document.body {
            Body::Application(application) => Some(App {
                set,
                document,
                application,
                channels: application
                    .channels
                    .iter()
                    .map(|channel| (channel.value.id.value.as_str(), channel))
                    .collect(),
            }),
            _ => None,
        })
        .collect()
}

/// R-APP-002's relational rules: channel ids unique, and a service's
/// `consumes` and `emits` naming no channel twice. The later of two is the
/// one reported.
pub(super) fn channel_shape(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for app in applications(set) {
        let ids = app
            .application
            .channels
            .iter()
            .map(|channel| &channel.value.id);
        findings.extend(repeated(&app, ids, "a second channel is declared as"));
        for service in app.services() {
            for list in [&service.value.consumes, &service.value.emits] {
                findings.extend(repeated(&app, list.iter(), "the list names a second time"));
            }
        }
    }
    findings
}

fn repeated<'n>(
    app: &App<'_>,
    names: impl Iterator<Item = &'n Located<String>>,
    what: &str,
) -> Vec<Finding> {
    let mut seen = BTreeSet::new();
    names
        .filter(|name| !seen.insert(name.value.as_str()))
        .map(|name| app.finding(Statement::App002, name, format!("{what} `{}`", name.value)))
        .collect()
}

/// R-APP-003: every channel a service consumes or emits is declared.
pub(super) fn channel_names(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for app in applications(set) {
        for service in app.services() {
            let service = &service.value;
            for name in service.consumes.iter().chain(&service.emits) {
                if !app.channels.contains_key(name.value.as_str()) {
                    let message =
                        format!("`{}` names no channel the application declares", name.value);
                    findings.push(app.finding(Statement::App003, name, message));
                }
            }
        }
    }
    findings
}

/// R-APP-004: every declared channel is emitted by a service and consumed by
/// a service. While the model refused a service's list, that list may have
/// named any channel, so the side it holds is not reported.
pub(super) fn channel_closure(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for app in applications(set) {
        for (key, role) in [(EMITS, "emits"), (CONSUMES, "consumes")] {
            if app
                .services()
                .any(|service| app.refused(&service.node.key(key)))
            {
                continue;
            }
            for channel in &app.application.channels {
                let id = &channel.value.id;
                if !app
                    .services()
                    .any(|service| lists(&service.value, key, &id.value))
                {
                    let message = format!("no service {role} the channel `{}`", id.value);
                    findings.push(app.finding(Statement::App004, id, message));
                }
            }
        }
    }
    findings
}

/// Whether the service's list under `key` names `channel`.
fn lists(service: &Service, key: &str, channel: &str) -> bool {
    let list = match key {
        EMITS => &service.emits,
        CONSUMES => &service.consumes,
        _ => &service.listens,
    };
    list.iter().any(|name| name.value == channel)
}

/// R-APP-005: every cycle passes through a service that declares a budget,
/// and no cycle runs over request-reply channels alone. Both are searches
/// for a cycle: among the services without a budget, over every channel,
/// and among all services, over the request-reply channels.
pub(super) fn budgets(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for app in applications(set) {
        let unbudgeted = |service: &Located<Service>| {
            service.value.budget.is_none() && !app.refused(&service.node.key(BUDGET))
        };
        for cycle in cycles(&app, unbudgeted, |_| true) {
            let message = format!(
                "the cycle {} passes through no service that declares a budget",
                named(&cycle)
            );
            findings.push(app.finding(Statement::App005, &cycle[0].id, message));
        }
        let request_reply = |channel: &str| app.is(channel, Pattern::RequestReply);
        for cycle in cycles(&app, |_| true, request_reply) {
            let message = format!(
                "the cycle {} runs over request-reply channels alone, and deadlocks whatever its \
                 budgets",
                named(&cycle)
            );
            findings.push(app.finding(Statement::App005, &cycle[0].id, message));
        }
    }
    findings
}

fn named(cycle: &[&Service]) -> String {
    let ids: Vec<&str> = cycle
        .iter()
        .map(|service| service.id.value.as_str())
        .collect();
    ids.join(" -> ")
}

/// Returns a cycle of the emit and consume graph among the services `node`
/// admits, over the channels `edge` admits, for each edge a depth-first
/// search finds closing one: the services on it in order, its first service
/// last again.
fn cycles<'s>(
    app: &App<'s>,
    node: impl Fn(&Located<Service>) -> bool,
    edge: impl Fn(&str) -> bool,
) -> Vec<Vec<&'s Service>> {
    let services: Vec<&Service> = app
        .services()
        .filter(|service| node(service))
        .map(|service| &service.value)
        .collect();
    let edges: Vec<Vec<usize>> = services
        .iter()
        .map(|from| {
            let emitted = |name: &str| from.emits.iter().any(|c| c.value == name) && edge(name);
            (0..services.len())
                .filter(|&to| services[to].consumes.iter().any(|c| emitted(&c.value)))
                .collect()
        })
        .collect();
    let mut found = Vec::new();
    let mut done = vec![false; services.len()];
    for start in 0..services.len() {
        walk(
            start,
            &edges,
            &mut Vec::new(),
            &mut done,
            &mut |cycle: &[usize]| {
                found.push(cycle.iter().map(|&index| services[index]).collect());
            },
        );
    }
    found
}

/// Walks the edges from `node` depth first, calling `close` with each cycle
/// an edge back onto the path closes.
fn walk(
    node: usize,
    edges: &[Vec<usize>],
    path: &mut Vec<usize>,
    done: &mut [bool],
    close: &mut impl FnMut(&[usize]),
) {
    if done[node] {
        return;
    }
    path.push(node);
    for &next in &edges[node] {
        if let Some(start) = path.iter().position(|&on_path| on_path == next) {
            let mut cycle = path[start..].to_vec();
            cycle.push(next);
            close(&cycle);
        } else {
            walk(next, edges, path, done, close);
        }
    }
    path.pop();
    done[node] = true;
}

/// R-APP-008: a service whose `instances.max` exceeds one consumes no
/// publish-subscribe channel.
pub(super) fn topic_scaling(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for app in applications(set) {
        for service in app.services().map(|s| &s.value).filter(|s| scaled(s)) {
            let topics = service
                .consumes
                .iter()
                .filter(|name| app.is(&name.value, Pattern::PublishSubscribe));
            for name in topics {
                let message = format!(
                    "`{}` runs more than one agent-instance and consumes the publish-subscribe \
                     channel `{}`",
                    service.id.value, name.value
                );
                findings.push(app.finding(Statement::App008, name, message));
            }
        }
    }
    findings
}

/// R-APP-017: a listener on a request-reply, publish-subscribe, or survey
/// channel declares no `instances.max` above one.
pub(super) fn scaled_listeners(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for app in applications(set) {
        for service in app.services().map(|s| &s.value).filter(|s| scaled(s)) {
            let single = service.listens.iter().filter(|name| {
                SINGLE_LISTENER
                    .iter()
                    .any(|pattern| app.is(&name.value, *pattern))
            });
            for name in single {
                let message = format!(
                    "`{}` listens on `{}`, whose listener runs one process, and runs more than \
                     one agent-instance",
                    service.id.value, name.value
                );
                findings.push(app.finding(Statement::App017, name, message));
            }
        }
    }
    findings
}

fn scaled(service: &Service) -> bool {
    service
        .instances
        .as_ref()
        .and_then(|instances| instances.value.max.as_ref())
        .is_some_and(|max| max.value > 1)
}

/// R-APP-016's listener rules: each pattern channel has exactly one
/// listener among the services that emit or consume it, and `listens` names
/// only pattern channels the service emits or consumes, a request-reply
/// channel's listener being its replier, the service that consumes it.
pub(super) fn listeners(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for app in applications(set) {
        findings.extend(listener_counts(&app));
        for service in app.services().map(|service| &service.value) {
            for name in &service.listens {
                if let Some(message) = listen_fault(&app, service, &name.value) {
                    findings.push(app.finding(Statement::App016, name, message));
                }
            }
        }
    }
    findings
}

/// Each pattern channel's listeners among its services, when they are not
/// exactly one. While the model refused a service's list, any channel's
/// count is undecided.
fn listener_counts(app: &App<'_>) -> Vec<Finding> {
    let lists_refused = app.services().any(|service| {
        [CONSUMES, EMITS, LISTENS]
            .iter()
            .any(|key| app.refused(&service.node.key(key)))
    });
    if lists_refused {
        return Vec::new();
    }
    let mut findings = Vec::new();
    for channel in &app.application.channels {
        let id = &channel.value.id;
        if !matches!(app.pattern(&id.value), Declared::Pattern(_)) {
            continue;
        }
        let count = app
            .services()
            .map(|service| &service.value)
            .filter(|service| on_channel(service, &id.value) && lists(service, LISTENS, &id.value))
            .count();
        if count != 1 {
            let message = format!(
                "the pattern channel `{}` has {count} listeners among its services, not one",
                id.value
            );
            findings.push(app.finding(Statement::App016, id, message));
        }
    }
    findings
}

/// What is wrong with `service` listening on `channel`, if anything. A
/// channel whose pattern the model refused decides nothing.
///
/// Reading: `listens` naming a channel the application does not declare
/// breaks "MUST name only channels that declare a `pattern`", since an
/// undeclared channel declares none; R-APP-003 covers `consumes` and `emits`
/// alone.
fn listen_fault(app: &App<'_>, service: &Service, channel: &str) -> Option<String> {
    let id = &service.id.value;
    if !app.channels.contains_key(channel) {
        return Some(format!(
            "`{id}` listens on `{channel}`, which the application does not declare"
        ));
    }
    match app.pattern(channel) {
        Declared::Direct => Some(format!(
            "`{channel}` declares no pattern, and only a pattern channel has a listener"
        )),
        Declared::Pattern(_) if !on_channel(service, channel) => Some(format!(
            "`{id}` listens on `{channel}`, which it neither emits nor consumes"
        )),
        Declared::Pattern(Pattern::RequestReply) if !lists(service, CONSUMES, channel) => {
            Some(format!(
                "`{id}` listens on the request-reply channel `{channel}`, and only its replier, \
                 the service that consumes it, does"
            ))
        }
        // A pattern the model refused decides nothing.
        Declared::Pattern(_) | Declared::Undecided => None,
    }
}

fn on_channel(service: &Service, channel: &str) -> bool {
    lists(service, CONSUMES, channel) || lists(service, EMITS, channel)
}

/// R-APP-011's first clause: the document a channel's `schema` names, and an
/// entry named where a channel's schema goes, declares kind `channel-schema`.
/// A schema the set could not read is an unresolved reference, not a finding.
pub(super) fn schema_kinds(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    let schemas = set
        .references()
        .iter()
        .filter(|reference| reference.accepts.contains(&Kind::ChannelSchema));
    for reference in schemas {
        let Target::Path(path) = &reference.target else {
            continue;
        };
        let Some(document) = set.document(path) else {
            continue;
        };
        let kind = document.header.kind.value;
        if kind != Kind::ChannelSchema {
            let message = format!(
                "the channel's schema {path} declares kind `{}`, not `channel-schema`",
                kind.name()
            );
            let (span, node) = (reference.span, reference.node.clone());
            findings.push(Finding::new(
                Statement::App011,
                &reference.from,
                span,
                node,
                message,
            ));
        }
    }
    findings.extend(entry_kinds(set));
    findings
}

/// Each entry named where a channel's schema goes that declares another
/// kind, found at its `kind`.
fn entry_kinds(set: &DocumentSet) -> Vec<Finding> {
    let positions = set
        .entry_positions()
        .filter(|(_, kinds)| kinds.contains(&Kind::ChannelSchema));
    let mut findings = Vec::new();
    for (path, kinds) in positions {
        let Some(document) = set.document(path) else {
            continue;
        };
        let kind = &document.header.kind;
        if !kinds.contains(&kind.value) {
            let message = format!(
                "{path} stands where a channel's schema goes and declares kind `{}`, not \
                 `channel-schema`",
                kind.value.name()
            );
            let (span, node) = (kind.span, kind.node.clone());
            findings.push(Finding::new(Statement::App011, path, span, node, message));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::found;
    use crate::finding::Statement;

    /// An application's head; a case's `channels` is on line 4 and its
    /// `services` on line 5.
    const HEAD: &str = "kind: application-profile\nschema_version: 1\napplication: a\n";

    /// One direct channel, `c`.
    const DIRECT: &str = "[{id: c, schema: s.yaml}]";

    /// An application of `channels` and `services`, each a flow sequence.
    fn app(channels: &str, services: &str) -> String {
        format!("{HEAD}channels: {channels}\nservices: {services}\n")
    }

    fn at(statement: Statement, text: &str) -> Vec<String> {
        found(statement, "a.yaml", &[("a.yaml", text)])
    }

    #[test]
    fn a_channel_declared_twice_is_found_at_the_second() {
        let text = app(
            "[{id: c, schema: s.yaml}, {id: c, schema: s.yaml}]",
            "[{id: x, source: x.yaml, emits: [c, c], consumes: [c]}]",
        );
        assert_eq!(
            at(Statement::App002, &text),
            [
                "a.yaml 4:42 /channels/1/id",
                "a.yaml 5:47 /services/0/emits/1"
            ]
        );
    }

    #[test]
    fn an_undeclared_channel_and_an_unfed_one_are_found() {
        let text = app(DIRECT, "[{id: x, source: x.yaml, emits: [c, d]}]");
        assert_eq!(
            at(Statement::App003, &text),
            ["a.yaml 5:47 /services/0/emits/1"]
        );
        assert_eq!(at(Statement::App004, &text), ["a.yaml 4:17 /channels/0/id"]);
    }

    #[test]
    fn a_refused_list_leaves_its_side_undecided() {
        let text = app(DIRECT, "[{id: x, source: x.yaml, emits: [c], consumes: c}]");
        assert_eq!(at(Statement::App004, &text), Vec::<String>::new());
    }

    #[test]
    fn a_self_loop_is_a_cycle_and_a_budget_or_a_refused_one_bounds_it() {
        let services = |budget: &str| {
            format!("[{{id: x, source: x.yaml, emits: [c], consumes: [c]{budget}}}]")
        };
        let open = app(DIRECT, &services(""));
        assert_eq!(at(Statement::App005, &open), ["a.yaml 5:17 /services/0/id"]);
        for budget in [", budget: 2", ", budget: -1"] {
            let bounded = app(DIRECT, &services(budget));
            assert_eq!(at(Statement::App005, &bounded), Vec::<String>::new());
        }
    }

    #[test]
    fn a_scaled_subscriber_and_a_scaled_listener_are_found() {
        let text = app(
            "[{id: c, schema: s.yaml, pattern: publish-subscribe}]",
            "[{id: p, source: p.yaml, emits: [c], listens: [c]}, \
             {id: x, source: x.yaml, consumes: [c], instances: {min: 1, max: 2}}]",
        );
        assert_eq!(
            at(Statement::App008, &text),
            ["a.yaml 5:98 /services/1/consumes/0"]
        );
        assert_eq!(at(Statement::App017, &text), Vec::<String>::new());
        let listener = text.replace("listens: [c]}", "listens: [c], instances: {max: 3}}");
        assert_eq!(
            at(Statement::App017, &listener),
            ["a.yaml 5:58 /services/0/listens/0"]
        );
    }

    #[test]
    fn a_push_pull_listener_may_scale() {
        let text = app(
            "[{id: c, schema: s.yaml, pattern: push-pull}]",
            "[{id: p, source: p.yaml, emits: [c], listens: [c], instances: {max: 3}}, \
             {id: x, source: x.yaml, consumes: [c]}]",
        );
        assert_eq!(at(Statement::App017, &text), Vec::<String>::new());
        assert_eq!(at(Statement::App016, &text), Vec::<String>::new());
    }

    #[test]
    fn a_refused_pattern_decides_no_listener() {
        let text = app(
            "[{id: c, schema: s.yaml, pattern: broadcast}]",
            "[{id: p, source: p.yaml, emits: [c], listens: [c]}, \
             {id: x, source: x.yaml, consumes: [c]}]",
        );
        assert_eq!(at(Statement::App016, &text), Vec::<String>::new());
    }

    #[test]
    fn a_listener_on_an_undeclared_channel_is_found() {
        let text = app(
            DIRECT,
            "[{id: x, source: x.yaml, emits: [c], consumes: [c], listens: [d]}]",
        );
        assert_eq!(
            at(Statement::App016, &text),
            ["a.yaml 5:73 /services/0/listens/0"]
        );
    }

    #[test]
    fn a_schema_of_another_kind_is_found_at_the_reference() {
        let text = app(
            DIRECT,
            "[{id: x, source: x.yaml, emits: [c], consumes: [c], budget: 1}]",
        );
        let other = "kind: machine\nschema_version: 1\nname: m\n";
        let files = [("a.yaml", text.as_str()), ("s.yaml", other)];
        assert_eq!(
            found(Statement::App011, "a.yaml", &files),
            ["a.yaml 4:28 /channels/0/schema"]
        );
        let schema = "kind: channel-schema\nschema_version: 1\ntype: object\n";
        let files = [("a.yaml", text.as_str()), ("s.yaml", schema)];
        assert_eq!(
            found(Statement::App011, "a.yaml", &files),
            Vec::<String>::new()
        );
    }
}

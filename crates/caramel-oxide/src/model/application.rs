// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The application-profile kind: an application's channels and its agent
//! services (the shape of R-APP-001, R-APP-002, R-APP-007, R-APP-010,
//! R-APP-015, and R-APP-016).
//!
//! Left to check, because each relates one channel or service to another: a
//! channel id unique among the channels and a list naming no channel twice
//! (R-APP-002), R-APP-003, R-APP-004, R-APP-005, R-APP-008, R-APP-011 (a
//! schema of kind `channel-schema`, which needs the schema's document),
//! R-APP-012, R-APP-016's listeners, R-APP-017, and R-APP-018. R-APP-019 is
//! not implemented: its "any of these fields without a mode" reaches
//! `instances`, which R-APP-007 lets any service declare.

use crate::finding::{NodePath, Statement};
use crate::syntax::Node;

use super::located::{Located, Value};
use super::read::{Fields, Reader, prose_at, value};
use super::transport::{NETWORK, Transport, rate_limit};

/// The words a channel's `pattern` takes (R-APP-015).
const PATTERNS: [(&str, Pattern); 4] = [
    ("request-reply", Pattern::RequestReply),
    ("publish-subscribe", Pattern::PublishSubscribe),
    ("push-pull", Pattern::PushPull),
    ("survey", Pattern::Survey),
];

/// The words a channel's `reliability` takes (R-APP-010).
const RELIABILITIES: [(&str, Reliability); 2] = [
    ("at-most-once", Reliability::AtMostOnce),
    ("at-least-once", Reliability::AtLeastOnce),
];

/// The transports this processor runs, as the reference implementation does
/// (R-APP-010).
const RUNS: [Transport; 1] = [Transport::Rest];

/// An application-profile document's body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Application {
    /// The application's name.
    pub name: Option<Located<String>>,
    /// The channels it declares.
    pub channels: Vec<Located<Channel>>,
    /// Its agent services, under `services` or the older `roots`.
    pub services: Vec<Located<Service>>,
    /// Governance a repository may keep: `ownership`, as written.
    pub ownership: Option<Located<Value>>,
    /// Governance: `module_status`, as written.
    pub module_status: Option<Located<Value>>,
    /// Governance: `capabilities`, as written.
    pub capabilities: Option<Located<Value>>,
    /// Deployment binding: `runtime`, as written.
    pub runtime: Option<Located<Value>>,
}

/// One channel an application declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Channel {
    /// The channel's lowercase-kebab id.
    pub id: Located<String>,
    /// The path of the channel-schema its items satisfy.
    pub schema: Option<Located<String>>,
    /// Its pattern; a direct channel when absent.
    pub pattern: Option<Located<Pattern>>,
    /// Its transport; `rest` when absent.
    pub transport: Option<Located<Transport>>,
    /// Its reliability; `at-most-once` when absent.
    pub reliability: Option<Located<Reliability>>,
    /// Its rate limit, in items per second.
    pub rate_limit: Option<Located<u64>>,
}

/// One agent service of an application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Service {
    /// The service's id.
    pub id: Located<String>,
    /// Who owns the service's source.
    pub ownership: Option<Located<String>>,
    /// The path of the service's agent-profile.
    pub source: Option<Located<String>>,
    /// The channels the service consumes.
    pub consumes: Vec<Located<String>>,
    /// The channels it emits.
    pub emits: Vec<Located<String>>,
    /// The pattern channels it listens on.
    pub listens: Vec<Located<String>>,
    /// The bound on each item chain through it.
    pub budget: Option<Located<u64>>,
    /// How many agent-instances of it run at once.
    pub instances: Option<Located<Instances>>,
    /// Deployment binding: `runtime_path`.
    pub runtime_path: Option<Located<String>>,
}

/// A service's instance range (R-APP-007).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instances {
    /// The fewest agent-instances, at least 0.
    pub min: Option<Located<u64>>,
    /// The most, at least 1 and never below `min`.
    pub max: Option<Located<u64>>,
}

/// A channel's pattern (R-APP-015).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    /// Many requesters, one replier, each request answered.
    RequestReply,
    /// One publisher, many subscribers.
    PublishSubscribe,
    /// A load-balanced pipeline.
    PushPull,
    /// One surveyor, answers collected until a deadline.
    Survey,
}

/// A channel's reliability (R-APP-010).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reliability {
    /// Each item delivered at most once.
    AtMostOnce,
    /// Each item delivered at least once.
    AtLeastOnce,
}

/// Reads an application-profile document's body from its root mapping.
pub(super) fn read(reader: &mut Reader, fields: &Fields<'_>) -> Application {
    const STATEMENT: Statement = Statement::App001;
    if fields.has("services") {
        let why = "it is the older spelling of `services`, and a specification declares one";
        reader.forbid(fields, "roots", STATEMENT, why);
    }
    let governance = |key: &str| fields.get(key).map(|field| value(field.value, &field.path));
    Application {
        name: reader.required_text(fields, "application", STATEMENT, "an application-profile"),
        channels: channels(reader, fields),
        services: services(reader, fields),
        ownership: governance("ownership"),
        module_status: governance("module_status"),
        capabilities: governance("capabilities"),
        runtime: governance("runtime"),
    }
}

/// Reads `channels`, a sequence of mappings (R-APP-002).
fn channels(reader: &mut Reader, fields: &Fields<'_>) -> Vec<Located<Channel>> {
    let Some(field) = fields.get("channels") else {
        return Vec::new();
    };
    let what = "`channels`";
    let Some(items) = reader.items(field.value, &field.path, Statement::App002, what) else {
        return Vec::new();
    };
    let mut channels = Vec::new();
    for (index, item) in items.iter().enumerate() {
        channels.extend(channel(reader, item, field.path.index(index)));
    }
    channels
}

/// Reads one channel: a lowercase-kebab `id`, a non-empty `schema`
/// (R-APP-002), and its pattern and attributes (R-APP-015, R-APP-010).
fn channel(reader: &mut Reader, node: &Node, path: NodePath) -> Option<Located<Channel>> {
    const STATEMENT: Statement = Statement::App002;
    let entry = reader.fields(node, &path, STATEMENT, "a channel")?;
    reader.require(&entry, "id", STATEMENT, "a channel");
    let id = reader.kebab_at(&entry, "id", STATEMENT);
    let schema = reader.required_text(&entry, "schema", STATEMENT, "a channel");
    let transport = reader.pick_at(&entry, "transport", Statement::App010, &NETWORK);
    if let Some(transport) = &transport
        && !RUNS.contains(&transport.value)
    {
        let message = "the channel's transport is not one this processor runs; it runs `rest`";
        reader.refuse(
            Statement::App010,
            transport.span,
            &transport.node,
            message.to_owned(),
        );
    }
    let channel = Channel {
        pattern: reader.pick_at(&entry, "pattern", Statement::App015, &PATTERNS),
        reliability: reader.pick_at(&entry, "reliability", Statement::App010, &RELIABILITIES),
        rate_limit: rate_limit(reader, &entry, Statement::App010),
        transport,
        schema,
        id: id?,
    };
    Some(Located::new(channel, node.span(), path))
}

/// Reads `services`, or its older spelling `roots` (R-APP-001).
fn services(reader: &mut Reader, fields: &Fields<'_>) -> Vec<Located<Service>> {
    const STATEMENT: Statement = Statement::App001;
    let key = if fields.has("services") || !fields.has("roots") {
        "services"
    } else {
        "roots"
    };
    let Some(field) = reader.require(fields, key, STATEMENT, "an application-profile") else {
        return Vec::new();
    };
    let what = format!("`{key}`");
    let Some(items) = reader.items(field.value, &field.path, STATEMENT, &what) else {
        return Vec::new();
    };
    let mut services = Vec::new();
    for (index, item) in items.iter().enumerate() {
        services.extend(service(reader, item, field.path.index(index)));
    }
    services
}

/// Reads one agent service, which carries `id`, `ownership`, and `source`
/// (R-APP-001).
fn service(reader: &mut Reader, node: &Node, path: NodePath) -> Option<Located<Service>> {
    const STATEMENT: Statement = Statement::App001;
    let what = "a services entry";
    let entry = reader.fields(node, &path, STATEMENT, what)?;
    let id = reader.required_text(&entry, "id", STATEMENT, what);
    let service = Service {
        ownership: reader.required_text(&entry, "ownership", STATEMENT, what),
        source: reader.required_text(&entry, "source", STATEMENT, what),
        consumes: reader.texts_at(&entry, "consumes", Statement::App002),
        emits: reader.texts_at(&entry, "emits", Statement::App002),
        listens: reader.texts_at(&entry, "listens", Statement::App016),
        budget: reader.positive_at(&entry, "budget", Statement::App002),
        instances: instances(reader, &entry),
        runtime_path: prose_at(&entry, "runtime_path"),
        id: id?,
    };
    Some(Located::new(service, node.span(), path))
}

/// Reads `instances`: an integer `min` of at least 0 and `max` of at least 1,
/// `max` never below `min` (R-APP-007).
fn instances(reader: &mut Reader, entry: &Fields<'_>) -> Option<Located<Instances>> {
    const STATEMENT: Statement = Statement::App007;
    let field = entry.get("instances")?;
    let range = reader.fields(field.value, &field.path, STATEMENT, "`instances`")?;
    let min = reader.integer_at(&range, "min", STATEMENT);
    let max = reader.integer_at(&range, "max", STATEMENT);
    if let Some(max) = &max {
        let low = min.as_ref().map_or(0, |min| min.value);
        let message = if max.value < 1 {
            Some("`instances.max` is at least 1".to_owned())
        } else if max.value < low {
            Some(format!(
                "`instances.max` {} lies below `instances.min` {low}",
                max.value
            ))
        } else {
            None
        };
        if let Some(message) = message {
            reader.refuse(STATEMENT, max.span, &max.node, message);
        }
    }
    let instances = Instances { min, max };
    Some(Located::new(instances, field.value.span(), field.path))
}

#[cfg(test)]
mod tests {
    use super::super::document::{Body, map};
    use super::super::tests_support::findings;

    /// An application-profile's first three lines; a case starts on line 4.
    const HEAD: &str = "kind: application-profile\nschema_version: 1\napplication: x\n";

    /// A services entry carrying what every entry carries.
    const SERVICE: &str = "{id: w, ownership: local, source: p.yaml";

    #[test]
    fn application_shapes_are_refused_where_they_are_written() {
        let cases: [(&str, String, &[&str]); 4] = [
            (
                "a channel id that is not kebab",
                format!(
                    "{HEAD}channels: [{{id: Ready_Issue, schema: s.yaml}}]\nservices: [{SERVICE}}}]\n"
                ),
                &["R-APP-002 4:17-4:28 /channels/0/id"],
            ),
            (
                "a budget of zero",
                format!("{HEAD}services: [{SERVICE}, budget: 0}}]\n"),
                &["R-APP-002 4:62-4:63 /services/0/budget"],
            ),
            (
                "an instance maximum of zero",
                format!("{HEAD}services: [{SERVICE}, instances: {{min: 0, max: 0}}}}]\n"),
                &["R-APP-007 4:79-4:80 /services/0/instances/max"],
            ),
            (
                "services written as a mapping",
                format!("{HEAD}services: {{w: {{}}}}\n"),
                &["R-APP-001 4:11-4:18 /services"],
            ),
        ];
        for (name, text, want) in cases {
            assert_eq!(findings(&text), want, "case: {name}");
        }
    }

    #[test]
    fn roots_alone_stand_for_services() {
        let text = format!("{HEAD}roots: [{SERVICE}}}]\n");
        let mapped = map("case.yaml", &text);
        assert!(mapped.findings().is_empty(), "{:?}", mapped.findings());
        let Some(Body::Application(application)) = mapped.document().map(|d| &d.body) else {
            panic!("expected an application");
        };
        assert_eq!(application.services[0].value.id.value, "w");
        assert_eq!(application.services[0].node.to_string(), "/roots/0");
    }
}

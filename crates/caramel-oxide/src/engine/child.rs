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

//! `self_invoke`: the effect of a tool that runs a child, another profile in a
//! process of its own, and the signal and the output the child's end gives
//! (srd024-the-tool-kinds R4).
//!
//! The core starts nothing. [`ChildTool::request`] builds the whole effect from
//! the declaration and the steps of the run, a host performs it, and
//! [`ChildTool::decide`] reads the [`ChildEnd`] the host gives back. A child's
//! machine is a part of its parent's closure, so [`check_children`] refuses a
//! run for what is wrong with a child before it begins.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use thiserror::Error;

use crate::check::{Agent, Checked};
use crate::model::Target;

use super::argv::{Fault, text};
use super::config;
use super::duration;
use super::exec::StartError;
use super::json::{self, Value};
use super::log::{Decided, StepLog};
use super::program::EngineError;
use super::run::Engine;
use super::selector::{FROM, Selector};
use super::signal::{TOOL_DONE, TOOL_FAILED};

/// The fields a `config` may have, and the one its `seed` has.
const FIELDS: [&str; 3] = ["profile", "seed", "request_from"];
const PARAMETERS: &str = "parameters";

/// How long a child may run (srd024-the-tool-kinds R4.6).
const LIMIT: Duration = Duration::from_mins(10);

/// Why a `self_invoke` is refused when the profile is loaded.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ChildConfigError {
    /// A field the tool needs is missing, empty, or of another type.
    #[error("config field {0:?} is missing, empty, or of another type")]
    Field(&'static str),
    /// A field is none a child has.
    #[error("config field {0:?} is none a self_invoke has")]
    Unknown(String),
    /// The profile's path leads nowhere.
    #[error("config field \"profile\" names {0}")]
    Nowhere(String),
    /// The child would have two requests.
    #[error("config names both seed and request_from")]
    TwoRequests,
    /// A parameter of `seed` opens as a selector and is none.
    #[error("seed parameter {name} {text:?} is no $from(label).path selector")]
    Parameter {
        /// The parameter.
        name: String,
        /// What it is declared as.
        text: String,
    },
    /// `request_from` is no selector that names its step.
    #[error("request_from {0:?} must be a $from(label).path selector")]
    RequestFrom(String),
}

/// The effect of a step that runs a child, which a host performs
/// (srd024-the-tool-kinds R4.1). The program, the standard library's root, and
/// the workspace are the parent's own and no part of the tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildRequest {
    /// The path of the child's agent-profile, as the loading resolved it. A
    /// relative one starts where the command was started.
    pub profile: String,
    /// The child's request, when it has one.
    pub request: Option<ChildInput>,
    /// How long the child may run, which is shorter than the effect's own limit.
    pub limit: Duration,
}

/// Where the request of a child is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChildInput {
    /// Here: the bytes of a file that the host writes for the child, which its
    /// owner alone can read, and removes when the child has ended.
    Bytes(Vec<u8>),
    /// In the file at this path, which a step before has written.
    At(Vec<u8>),
}

/// How a child ended, or why it did not run. An output is what it wrote to
/// standard output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChildEnd {
    /// The child exited.
    Exited {
        /// Its exit status.
        status: i32,
        /// What it wrote.
        output: Vec<u8>,
    },
    /// The child has no exit status to go by: a signal ended it, or the host
    /// ended a process that still held its output after it.
    Broken {
        /// What it wrote.
        output: Vec<u8>,
    },
    /// The host ended the child at its time limit.
    TimedOut {
        /// What it wrote, until it was asked to end and while it did.
        output: Vec<u8>,
    },
    /// The child did not start.
    NotStarted(StartError),
    /// The file of its request could not be written, so no child started.
    NoRequest {
        /// The path of the file.
        path: String,
        /// The system's own words for the reason.
        reason: String,
    },
}

/// A `self_invoke` tool, read from its `config`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildTool {
    name: String,
    profile: String,
    input: Option<Input>,
}

/// What gives a child its request.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Input {
    /// `seed`: an object of these parameters.
    Seed(BTreeMap<String, Parameter>),
    /// `request_from`: a text that is the path of a file.
    From(Selector),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Parameter {
    Text(String),
    Read(Selector),
}

impl ChildTool {
    /// Creates the tool `name` that `config` declares. `profile` is where the
    /// profile leads that the `config` names, from
    /// [`Agent::children`](crate::check::Agent::children).
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the `config`, which refuses the profile.
    pub fn new(
        name: &str,
        config: &Value,
        profile: Option<&Target>,
    ) -> Result<Self, ChildConfigError> {
        config::known(config, &FIELDS).map_err(ChildConfigError::Unknown)?;
        let profile = match (config::text(config, "profile"), profile) {
            (Some(_), Some(Target::Path(path))) => path.clone(),
            (Some(path), Some(nowhere)) => {
                return Err(ChildConfigError::Nowhere(lost(path, nowhere)));
            }
            (None, _) | (_, None) => return Err(ChildConfigError::Field("profile")),
        };
        let seed = config.get("seed").map(seed).transpose()?;
        let from = match config.get("request_from").map(Value::as_str) {
            None | Some(Some("")) => None,
            Some(Some(text)) => Some(
                Selector::labelled(text)
                    .ok_or_else(|| ChildConfigError::RequestFrom(text.to_owned()))?,
            ),
            Some(None) => return Err(ChildConfigError::Field("request_from")),
        };
        let input = match (seed, from) {
            (Some(_), Some(_)) => return Err(ChildConfigError::TwoRequests),
            (Some(parameters), None) => Some(Input::Seed(parameters)),
            (None, from) => from.map(Input::From),
        };
        Ok(Self {
            name: name.to_owned(),
            profile,
            input,
        })
    }

    /// Returns the path of the child's profile.
    pub(super) fn profile(&self) -> &str {
        &self.profile
    }

    /// Returns how long the child may run.
    pub(super) fn limit() -> Duration {
        LIMIT
    }

    /// Builds the effect of a step from the steps of `log`.
    ///
    /// # Errors
    ///
    /// Returns the end of the step when the child's request cannot be built. No
    /// child starts then, and the output is the reason.
    pub fn request(&self, log: &StepLog) -> Result<ChildRequest, Decided> {
        let request = match &self.input {
            None => None,
            Some(Input::Seed(parameters)) => Some(self.seeded(parameters, log)?),
            Some(Input::From(selector)) => Some(self.named(selector, log)?),
        };
        Ok(ChildRequest {
            profile: self.profile.clone(),
            request,
            limit: LIMIT,
        })
    }

    /// Returns the request that `seed` makes: the JSON object of its parameters,
    /// each of which keeps its type.
    fn seeded(
        &self,
        parameters: &BTreeMap<String, Parameter>,
        log: &StepLog,
    ) -> Result<ChildInput, Decided> {
        let values = parameters.iter().map(|(name, parameter)| {
            let value = match parameter {
                Parameter::Text(text) => text.as_str().into(),
                Parameter::Read(selector) => match selector.read(log) {
                    Ok(read) => read.value(),
                    Err(error) => {
                        let (tool, selector) = (&self.name, selector.text());
                        return Err(Decided::failed(format!(
                            "{tool}: seed parameter {name} {selector:?} did not resolve: {error}"
                        )));
                    }
                },
            };
            Ok((name.clone(), value))
        });
        let values: Value = values.collect::<Result<_, _>>().map(Value::Object)?;
        Ok(ChildInput::Bytes(json::json(&values).into_bytes()))
    }

    /// Returns the request that `request_from` names.
    fn named(&self, selector: &Selector, log: &StepLog) -> Result<ChildInput, Decided> {
        let path = selector.read(log).map_err(Fault::from).and_then(text);
        let path = path.and_then(|path| {
            if path.is_empty() {
                Err(Fault::Empty)
            } else {
                Ok(path)
            }
        });
        path.map(ChildInput::At).map_err(|fault| {
            let why = match fault {
                // Its text names the selector already.
                Fault::Read(error) => error.to_string(),
                fault => format!("selector {:?}{fault}", selector.text()),
            };
            Decided::failed(format!("{}: request_from: {why}", self.name))
        })
    }

    /// Decides how the step ended from how the child did (R-RUN-004). The output
    /// is the child's own and nothing else, so a reason is for the run's reader
    /// alone.
    #[must_use]
    pub fn decide(&self, end: ChildEnd) -> Decided {
        let name = &self.name;
        match end {
            ChildEnd::Exited { status: 0, output } => Decided::raised(TOOL_DONE, output),
            ChildEnd::Exited { status: _, output } | ChildEnd::Broken { output } => {
                Decided::raised(TOOL_FAILED, output)
            }
            ChildEnd::TimedOut { output } => {
                let limit = duration::write(LIMIT);
                Decided::raised(TOOL_FAILED, output)
                    .because(format!("{name}: the child ran longer than {limit}"))
            }
            ChildEnd::NotStarted(error) => {
                Decided::raised(TOOL_FAILED, "").because(format!("{name}: {error}"))
            }
            ChildEnd::NoRequest { path, reason } => {
                Decided::failed(format!("{name}: write seed request: open {path}: {reason}"))
            }
        }
    }
}

/// Reads the parameters of a `seed`. A text that is a `$from(label).path`
/// selector is read when the step runs, and any other one is the value, a
/// `$.path` among them.
fn seed(seed: &Value) -> Result<BTreeMap<String, Parameter>, ChildConfigError> {
    let fields = seed.as_object().ok_or(ChildConfigError::Field("seed"))?;
    let unknown = |field| ChildConfigError::Unknown(format!("seed.{field}"));
    config::known(seed, &[PARAMETERS]).map_err(unknown)?;
    let parameters = fields.get(PARAMETERS).and_then(Value::as_object);
    let parameters = parameters
        .filter(|parameters| !parameters.is_empty())
        .ok_or(ChildConfigError::Field("seed.parameters"))?;
    let read = parameters.iter().map(|(name, value)| {
        let text = value
            .as_str()
            .ok_or(ChildConfigError::Field("seed.parameters"))?;
        let parameter = match Selector::labelled(text) {
            Some(selector) => Parameter::Read(selector),
            None if text.starts_with(FROM) => {
                return Err(ChildConfigError::Parameter {
                    name: name.clone(),
                    text: text.to_owned(),
                });
            }
            None => Parameter::Text(text.to_owned()),
        };
        Ok((name.clone(), parameter))
    });
    read.collect()
}

/// Says what is missing for the path `written` to lead somewhere.
fn lost(written: &str, target: &Target) -> String {
    match target {
        Target::Path(path) => path.clone(),
        Target::UndeclaredRoot(root) => {
            format!("{written}, and no profile's `libraries` declares the library root {root}")
        }
        Target::UndeclaredPackage(package) => {
            format!("{written}, and no profile's `packages` declares the package {package}")
        }
        Target::NoDirectory(name) => {
            format!("{written}, and {name} has no directory in this run")
        }
        Target::UnknownPackage(package) => {
            format!("{written}, and no packages.yaml names the package {package}")
        }
        Target::PackageSource { package, index } => {
            format!(
                "{written}, and the package {package} has a prefix or more than one source in {index}"
            )
        }
        Target::NotADependency { package, of } => {
            format!("{written}, and {package} is not among the dependencies of the package {of}")
        }
    }
}

/// Why a run is refused for its children.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ChildError<E> {
    /// A child's profile cannot be read, or the checker refuses it, as the
    /// caller says.
    #[error("the profile {profile} of a child is refused")]
    Profile {
        /// The profile's path.
        profile: String,
        /// The caller's reason.
        error: E,
    },
    /// The engine does not run a child's profile.
    #[error("the profile {profile} of a child is refused: {error}")]
    Engine {
        /// The profile's path.
        profile: String,
        /// The engine's reason.
        error: EngineError,
    },
    /// A profile is its own child, or the child of one of its children.
    #[error("a child starts the profile it is a child of: {}", .0.join(" starts "))]
    Cycle(Vec<String>),
}

/// Checks the profiles of the children that the machine of `engine` starts, and
/// of theirs in turn, before it runs (srd024-the-tool-kinds R4.2). `profile` is
/// the path of its own, and `load` reads and checks the profile at a path, each
/// one once.
///
/// # Errors
///
/// Returns the first reason to refuse the run. A profile that would start
/// itself, directly or through another, is one.
pub fn check_children<E>(
    profile: &str,
    engine: &Engine,
    mut load: impl FnMut(&str) -> Result<Checked<Agent>, E>,
) -> Result<(), ChildError<E>> {
    let mut line = vec![profile.to_owned()];
    descend(engine, &mut line, &mut BTreeSet::new(), &mut load)
}

/// Checks the children of the profile at the end of `line`, which begins with
/// the run's own and holds each one that started the next. Those in `passed`
/// have been checked with all of theirs.
fn descend<E>(
    engine: &Engine,
    line: &mut Vec<String>,
    passed: &mut BTreeSet<String>,
    load: &mut impl FnMut(&str) -> Result<Checked<Agent>, E>,
) -> Result<(), ChildError<E>> {
    for child in engine.children() {
        let profile = child.to_owned();
        if line.contains(&profile) {
            line.push(profile);
            return Err(ChildError::Cycle(line.clone()));
        }
        if passed.contains(&profile) {
            continue;
        }
        let agent = load(&profile).map_err(|error| ChildError::Profile {
            profile: profile.clone(),
            error,
        })?;
        let engine = Engine::new(agent, None).map_err(|error| ChildError::Engine {
            profile: profile.clone(),
            error,
        })?;
        line.push(profile.clone());
        descend(&engine, line, passed, load)?;
        line.pop();
        passed.insert(profile);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::log::LogStep;
    use super::*;

    const PATH: &str = "/w/child/profile.yaml";

    fn child(config: &str) -> Result<ChildTool, ChildConfigError> {
        let config = json::parse(config).expect("a config");
        ChildTool::new("c", &config, Some(&Target::Path(PATH.to_owned())))
    }

    /// Returns the tool `c` whose config has `fields` beside its `profile`.
    fn tool(fields: &str) -> ChildTool {
        child(&format!(r#"{{"profile": "child/profile.yaml"{fields}}}"#)).expect("a tool")
    }

    fn seeded(parameters: &str) -> ChildTool {
        tool(&format!(r#", "seed": {{"parameters": {parameters}}}"#))
    }

    /// Returns the request `tool` gives its child over `log`, or why it has none.
    fn request(tool: &ChildTool, log: &StepLog) -> String {
        match tool.request(log) {
            Ok(ChildRequest { request, .. }) => match request {
                None => "no request".to_owned(),
                Some(ChildInput::Bytes(bytes)) => json::text(&bytes).into_owned(),
                Some(ChildInput::At(path)) => format!("at {}", json::text(&path)),
            },
            Err(decided) => {
                assert_eq!(decided.signal, None);
                assert_eq!(
                    decided.error.as_deref(),
                    Some(&*json::text(&decided.output))
                );
                json::text(&decided.output).into_owned()
            }
        }
    }

    #[test]
    fn the_request_is_the_whole_effect() {
        let log = StepLog::default();
        let want = |request| ChildRequest {
            profile: PATH.to_owned(),
            request,
            limit: Duration::from_mins(10),
        };
        assert_eq!(tool("").request(&log), Ok(want(None)));
        assert_eq!(
            tool(r#", "request_from": """#).request(&log),
            Ok(want(None))
        );
        let bytes = ChildInput::Bytes(b"{\"a\":\"v\"}".to_vec());
        assert_eq!(seeded(r#"{"a": "v"}"#).request(&log), Ok(want(Some(bytes))));
    }

    #[test]
    fn a_seed_is_an_object_whose_parameters_keep_their_types() {
        let log = StepLog::new(Some(
            br#"{"s": "a <b>\n", "n": 3, "t": true, "z": null, "l": ["x", 1], "o": {"b": 1, "a": 2}}"#,
        ));
        let read = seeded(
            r#"{"s": "$from(seed).s", "n": "$from(seed).n", "t": "$from(seed).t",
                "z": "$from(seed).z", "o": "$from(seed).o", "l": "$from(seed).l",
                "a": "$.s", "e": "", "x": "lit $from(seed).s"}"#,
        );
        assert_eq!(
            request(&read, &log),
            concat!(
                r#"{"a":"$.s","e":"","l":["x",1],"n":3,"o":{"a":2,"b":1},"#,
                r#""s":"a \u003cb\u003e\n","t":true,"x":"lit $from(seed).s","z":null}"#,
            )
        );
        let missing = seeded(r#"{"b": "$from(seed).u", "a": "$from(gone).u"}"#);
        assert_eq!(
            request(&seeded(r#"{"b": "$from(seed).u"}"#), &log),
            "c: seed parameter b \"$from(seed).u\" did not resolve: \
             selector \"$from(seed).u\": path \"u\" not found in step \"seed\" output"
        );
        let first = request(&missing, &log);
        assert!(first.starts_with("c: seed parameter a "), "{first}");
    }

    #[test]
    fn request_from_is_a_text_that_names_a_file() {
        let request = |value: &str| {
            let log = StepLog::new(Some(format!(r#"{{"v": {value}}}"#).as_bytes()));
            request(&tool(r#", "request_from": "$from(seed).v""#), &log)
        };
        let start = r#"c: request_from: selector "$from(seed).v""#;
        for (value, want) in [
            (r#""/t/a b.json""#, "at /t/a b.json".to_owned()),
            (r#""-x""#, "at -x".to_owned()),
            (r#""""#, format!("{start} resolved to an empty string")),
            ("3", format!("{start} resolved to float64, want string")),
            ("null", format!("{start} resolved to <nil>, want string")),
            (
                "[]",
                format!("{start} resolved to []interface {{}}, want string"),
            ),
        ] {
            assert_eq!(request(value), want, "{value}");
        }
        let mut log = StepLog::default();
        log.push(LogStep {
            tool: "write".to_owned(),
            label: None,
            signal: TOOL_DONE.to_owned(),
            output: b"/t/\xff".to_vec(),
        });
        let whole = tool(r#", "request_from": "$from(write).$""#).request(&log);
        let at = whole.expect("a request").request;
        assert_eq!(at, Some(ChildInput::At(b"/t/\xff".to_vec())));
    }

    #[test]
    fn how_a_child_ended_decides_the_step() {
        let refused = || StartError::Refused {
            path: "/b/agent".to_owned(),
            reason: "permission denied".to_owned(),
        };
        let exited = |status, output: &[u8]| ChildEnd::Exited {
            status,
            output: output.to_vec(),
        };
        let broken = b"cut\n".to_vec();
        for (end, signal, output, error) in [
            (exited(0, b"a\xff\n\n"), TOOL_DONE, &b"a\xff\n\n"[..], None),
            (exited(0, b""), TOOL_DONE, b"", None),
            (exited(1, b"why\n"), TOOL_FAILED, b"why\n", None),
            (exited(2, b""), TOOL_FAILED, b"", None),
            (
                ChildEnd::Broken { output: broken },
                TOOL_FAILED,
                b"cut\n",
                None,
            ),
            (
                ChildEnd::TimedOut {
                    output: b"so far\n".to_vec(),
                },
                TOOL_FAILED,
                b"so far\n",
                Some("c: the child ran longer than 10m0s"),
            ),
            (
                ChildEnd::NotStarted(refused()),
                TOOL_FAILED,
                b"",
                Some("c: fork/exec /b/agent: permission denied"),
            ),
        ] {
            let decided = tool("").decide(end.clone());
            assert_eq!(decided.signal.as_deref(), Some(signal), "{end:?}");
            assert_eq!(decided.output, output, "{end:?}");
            assert_eq!(decided.error.as_deref(), error, "{end:?}");
        }
        let unwritten = tool("").decide(ChildEnd::NoRequest {
            path: "/t/agent-seed-1.json".to_owned(),
            reason: "no space left on device".to_owned(),
        });
        let error = "c: write seed request: open /t/agent-seed-1.json: no space left on device";
        assert_eq!(unwritten.signal, None);
        assert_eq!(unwritten.output, error.as_bytes());
        assert_eq!(unwritten.error.as_deref(), Some(error));
    }

    #[test]
    fn a_config_that_starts_no_child_is_refused() {
        let with = |fields: &str| format!(r#"{{"profile": "p", {fields}}}"#);
        let parameters =
            |parameters: &str| with(&format!(r#""seed": {{"parameters": {parameters}}}"#));
        let missing =
            |field: &str| format!("config field {field:?} is missing, empty, or of another type");
        for (config, want) in [
            ("{}".to_owned(), missing("profile")),
            ("null".to_owned(), missing("profile")),
            (r#"{"profile": ""}"#.to_owned(), missing("profile")),
            (r#"{"profile": 3}"#.to_owned(), missing("profile")),
            (
                with(r#""args": []"#),
                r#"config field "args" is none a self_invoke has"#.to_owned(),
            ),
            (with(r#""seed": null"#), missing("seed")),
            (with(r#""seed": {}"#), missing("seed.parameters")),
            (parameters("{}"), missing("seed.parameters")),
            (parameters(r#"{"a": 3}"#), missing("seed.parameters")),
            (parameters(r#"{"a": null}"#), missing("seed.parameters")),
            (
                with(r#""seed": {"parameters": {"a": "x"}, "b": 1}"#),
                r#"config field "seed.b" is none a self_invoke has"#.to_owned(),
            ),
            (
                parameters(r#"{"a": "$from(seed)"}"#),
                r#"seed parameter a "$from(seed)" is no $from(label).path selector"#.to_owned(),
            ),
            (with(r#""request_from": 3"#), missing("request_from")),
            (
                with(r#""request_from": "$.p""#),
                r#"request_from "$.p" must be a $from(label).path selector"#.to_owned(),
            ),
            (
                with(r#""request_from": "/t/a.json""#),
                r#"request_from "/t/a.json" must be a $from(label).path selector"#.to_owned(),
            ),
            (
                with(r#""request_from": "$from(seed).p", "seed": {"parameters": {"a": "x"}}"#),
                "config names both seed and request_from".to_owned(),
            ),
        ] {
            let error = child(&config).expect_err(&config);
            assert_eq!(error.to_string(), want, "{config}");
        }
    }

    #[test]
    fn a_profile_that_leads_nowhere_is_refused() {
        let config = json::parse(r#"{"profile": "lib/x.yaml"}"#).expect("a config");
        let lost = |target: Option<&Target>| {
            ChildTool::new("c", &config, target).map_err(|error| error.to_string())
        };
        for (target, want) in [
            (
                Target::UndeclaredRoot("lib".to_owned()),
                "no profile's `libraries` declares the library root lib",
            ),
            (
                Target::UndeclaredPackage("p".to_owned()),
                "no profile's `packages` declares the package p",
            ),
            (
                Target::NoDirectory("core".to_owned()),
                "core has no directory in this run",
            ),
        ] {
            let want = format!(r#"config field "profile" names lib/x.yaml, and {want}"#);
            assert_eq!(lost(Some(&target)), Err(want));
        }
        assert!(lost(None).is_err());
    }
}

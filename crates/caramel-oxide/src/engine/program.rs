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

//! A checked agent as the loop runs it: each state's transitions by their
//! signal, the tools they run, and the machine's limits.
//!
//! The checker decides what a statement of Loom refuses. What is refused here
//! is what no statement decides before a run, as a builtin tool's `config`, and
//! what Loom has and no word without a model uses, so that nothing a machine
//! asks for is left out in silence (srd023-the-run R2.5, non-goals).

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use thiserror::Error;

use crate::check::{Agent, Types};
use crate::model::{
    Action, Budget, Builtin, Failure, ForEach, Located, Machine, Mode, SELF_INVOKE, Tool, ToolKind,
    Transition, TypeDecl,
};

use super::chat::{self, ChatTool, Choices, Conversation};
use super::child::ChildTool;
use super::compose::Compose;
use super::config::ConfigError;
use super::duration;
use super::effect::{Outcome, Request};
use super::exec::ExecTool;
use super::file::{FileKind, FileTool};
use super::finished::Status;
use super::go;
use super::json;
use super::lines;
use super::log::{Decided, StepLog};
use super::predicate::Predicate;
use super::resource::{ResourceKind, ResourceTool};
use super::rest::RestTool;
use super::selector::Selector;
use super::signal::COMMAND_ERROR;
use super::structured::ParseStructured;
use super::vector::NormalizeVector;

use EngineError::{Incomplete, Unsupported};

/// The builtins the engine runs, by their `init`.
const VALUE_PREDICATE: &str = "value_predicate";
const COMPOSE: &str = "compose";
const REST_CLIENT_INVOKE: &str = "rest_client_invoke";
const NORMALIZE_VECTOR: &str = "normalize_vector";
const PARSE_STRUCTURED: &str = "parse_structured";

/// Why the engine does not run a checked agent. The profile is refused, as one
/// with a finding is (srd023-the-run R2.5).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EngineError {
    /// A tool is declared in a way that its kind cannot run.
    #[error("tool {tool}: {error}")]
    Config {
        /// The tool.
        tool: String,
        /// What is wrong with its declaration, in its kind's words.
        error: ConfigError,
    },
    /// A model could choose the tool in no state (R-TOOL-010).
    #[error("a model can choose tool {0} in no state that a $tool transition leads to")]
    NoPhase(String),
    /// A model could choose the tool, and not be shown its input.
    #[error("the input of tool {0} has no schema that a model can be shown")]
    Unshown(String),
    /// A tool offers or takes the tools of a state that the machine lacks.
    #[error("tool {tool} has the manifest_state {state}, which the machine lacks")]
    NoState {
        /// The tool.
        tool: String,
        /// The state it names.
        state: String,
    },
    /// A tool on the way to a `$tool` transition offers or takes the tools of
    /// another state than the transition leads to (srd023-the-run R9.3).
    #[error(
        "tool {tool} has the manifest_state {state}, and the $tool transition leads to {target}"
    )]
    ManifestState {
        /// The tool.
        tool: String,
        /// The state it names.
        state: String,
        /// The state the transition leads to.
        target: String,
    },
    /// The `output_cap` of a tool is no number, or one above 64 bits.
    #[error("tool {0} has an output_cap that is no number of 64 bits")]
    OutputCap(String),
    /// A tool that a transition runs has a limit of its own that does not end it
    /// before the machine's does (srd024-the-tool-kinds R4.6, R5.11).
    #[error("tool {tool} may take {own}, and the command_timeout of {limit} has to be longer")]
    Limit {
        /// The tool.
        tool: String,
        /// Its own limit.
        own: String,
        /// The machine's.
        limit: String,
    },
    /// A tool is of a kind the engine does not have.
    #[error("tool {tool} is a builtin {init:?}, which the engine does not have")]
    Builtin {
        /// The tool.
        tool: String,
        /// The builtin it is.
        init: String,
    },
    /// An action names a tool that the profile does not select.
    #[error("the machine's action {0} is no tool of the profile")]
    Action(String),
    /// The machine has no limit, or one that bounds nothing (R-MACH-013).
    #[error("the machine's budget has no {0} that bounds a run")]
    Budget(&'static str),
    /// A `report_output` is no `$.path` selector.
    #[error("the transition of {state} on {signal} has a report_output that is no $.path selector")]
    ReportOutput {
        /// The state the transition leaves.
        state: String,
        /// The signal it leaves on.
        signal: String,
    },
    /// The machine uses a part of Loom that the engine does not run.
    #[error("the engine does not run {0}")]
    Unsupported(&'static str),
    /// The agent lacks what a checked machine has.
    #[error("the machine has no {0}")]
    Incomplete(&'static str),
}

/// What a tool does when its step runs: the runner's table of kinds, with an
/// entry for each kind of tool. An entry builds the kind's effect and decides
/// its step, so a new kind is an entry here and no branch of the loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Runner {
    /// A host runs its program.
    Exec(ExecTool),
    /// The core compares two values.
    Predicate(Predicate),
    /// The core builds a text.
    Compose(Compose),
    /// A host runs a child.
    Child(ChildTool),
    /// A host sends a request.
    Rest(Box<RestTool>),
    /// It is about a conversation with a model, which a host may have to ask.
    Chat(ChatTool),
    /// A host works on a file, or searches the files.
    File(FileTool),
    /// The core makes a vector flat.
    Vector(NormalizeVector),
    /// A host lists or reads the files of a corpus.
    Resource(ResourceTool),
    /// The core reads a text as JSON and holds it to a schema.
    Structured(Box<ParseStructured>),
}

impl Runner {
    /// Builds the runner of a tool from its declaration: an exec tool, or the
    /// builtin its `init` names.
    fn new(tool: &Tool, agent: &Agent, choices: &Choices) -> Result<Self, EngineError> {
        let name = &tool.name.value;
        let refused = |error| EngineError::Config {
            tool: name.clone(),
            error,
        };
        let builtin = match &tool.kind {
            Some(ToolKind::Exec(exec)) => {
                let built = ExecTool::new(tool, exec, &agent.types).map(Self::Exec);
                return built.map_err(|error| refused(error.into()));
            }
            Some(ToolKind::Builtin(builtin)) => builtin.as_ref(),
            None => return Err(Incomplete("kind for one of its tools")),
        };
        let init = text(builtin.init.as_ref()).unwrap_or_default();
        match Self::builtin(&init, tool, builtin, agent, choices) {
            Ok(Some(runner)) => Ok(runner),
            Ok(None) => Err(EngineError::Builtin {
                tool: name.clone(),
                init,
            }),
            Err(error) => Err(refused(error)),
        }
    }

    /// Builds the runner of the builtin `init`, or returns `None` for one that
    /// the engine does not have.
    fn builtin(
        init: &str,
        tool: &Tool,
        builtin: &Builtin,
        agent: &Agent,
        choices: &Choices,
    ) -> Result<Option<Self>, ConfigError> {
        let name = &tool.name.value;
        let config = builtin.config.as_ref();
        let config = config.map_or(json::Value::Null, |config| json::declared(&config.value));
        Ok(Some(match init {
            VALUE_PREDICATE => Self::Predicate(Predicate::new(name, &config)?),
            COMPOSE => Self::Compose(Compose::new(&config)?),
            NORMALIZE_VECTOR => Self::Vector(NormalizeVector::new(name, &config)?),
            PARSE_STRUCTURED => {
                let declared = builtin.config.as_ref();
                Self::Structured(Box::new(ParseStructured::new(name, &config, declared)?))
            }
            SELF_INVOKE => Self::Child(ChildTool::new(name, &config, agent.children.get(name))?),
            REST_CLIENT_INVOKE => Self::Rest(Box::new(RestTool::new(name, &config, &agent.rest)?)),
            init => {
                if let Some(kind) = FileKind::of(init) {
                    return Ok(Some(Self::File(FileTool::new(
                        kind,
                        builtin.output_cap.as_ref(),
                    )?)));
                }
                if let Some(kind) = ResourceKind::of(init) {
                    return Ok(Some(Self::Resource(ResourceTool::new(kind, &config)?)));
                }
                let budget = agent.machine.budget.as_ref();
                let limit = budget.and_then(|at| at.value.max_consecutive_parse_errors.as_ref());
                let limit = limit.map_or(0, |most| most.value);
                let dialect = agent.dialects.get(name);
                match ChatTool::new(init, tool, &config, dialect, choices, limit) {
                    Some(chat) => Self::Chat(chat?),
                    None => return Ok(None),
                }
            }
        }))
    }

    /// Returns how long the tool may take by itself, when it has such a limit
    /// beside the machine's.
    fn limit(&self) -> Option<Duration> {
        match self {
            Self::Child(_) => Some(ChildTool::limit()),
            Self::Rest(rest) => Some(rest.longest()),
            Self::Chat(chat) => chat.limit(),
            Self::Exec(_)
            | Self::Predicate(_)
            | Self::Compose(_)
            | Self::File(_)
            | Self::Vector(_)
            | Self::Resource(_)
            | Self::Structured(_) => None,
        }
    }

    /// Begins a step of the tool `name` over the steps of `log`. Returns the
    /// request of the effect that a host performs, or how the step ended when
    /// the core decides it, or when no request can be built. A model is told
    /// at most `cap` lines of the output of the step before.
    pub(super) fn begin(
        &self,
        name: &str,
        log: &StepLog,
        conversation: &mut Conversation,
        cap: Option<usize>,
    ) -> Result<Request, Decided> {
        match self {
            Self::Predicate(predicate) => Err(predicate.decide(log)),
            Self::Compose(compose) => Err(compose.decide(log)),
            Self::Vector(vector) => Err(vector.decide(log)),
            Self::Structured(structured) => Err(structured.decide(log)),
            Self::Exec(exec) => exec.request(log).map(Request::Exec),
            Self::Child(child) => child.request(log).map(Request::Child),
            Self::Rest(rest) => rest.request(log).map(Request::Rest),
            Self::Chat(chat) => {
                let request = chat.request(name, conversation, log, cap);
                request.map(Request::Chat)
            }
            Self::File(file) => file.request(log).map(Request::File),
            Self::Resource(resource) => resource.request(log).map(Request::Resource),
        }
    }

    /// Decides a step from what became of its effect, which took `limit` at the
    /// most. `log` is the one its request was built from. Returns `None` for an
    /// outcome of another kind than the request.
    pub(super) fn end(
        &self,
        outcome: Outcome,
        log: &StepLog,
        conversation: &mut Conversation,
        limit: Duration,
    ) -> Option<Decided> {
        Some(match (outcome, self) {
            (Outcome::Exec(end), Self::Exec(exec)) => exec.decide(end, limit),
            (Outcome::Child(end), Self::Child(child)) => child.decide(end),
            (Outcome::Rest(end), Self::Rest(rest)) => rest.decide(log, end),
            (Outcome::Chat(end), Self::Chat(chat)) => chat.decide(conversation, end),
            (Outcome::File(end), Self::File(file)) => return file.decide(log, end, limit),
            (Outcome::Resource(end), Self::Resource(resource)) => {
                return resource.decide(log, end, limit);
            }
            (
                Outcome::Exec(_)
                | Outcome::Child(_)
                | Outcome::Rest(_)
                | Outcome::Chat(_)
                | Outcome::File(_)
                | Outcome::Resource(_),
                _,
            ) => return None,
            (Outcome::Raised { signal, output }, _) if signal == COMMAND_ERROR => {
                let error = json::text(&output).into_owned();
                Decided::broken(output, error)
            }
            (Outcome::Raised { signal, output }, runner) => {
                if let Self::Chat(chat) = runner {
                    chat.raised(conversation, &signal, &output);
                }
                Decided::raised(&signal, output)
            }
        })
    }
}

/// A tool of the agent, with its declaration, whose signature its messages are
/// held to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Runnable {
    pub(super) declared: Tool,
    pub(super) runner: Runner,
    /// The most lines of its output that a model is told.
    cap: Option<usize>,
}

/// The number of a tool in a [`Program`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct ToolId(usize);

/// The number of a transition in a [`Program`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct RouteId(usize);

/// A transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Route {
    pub(super) next: String,
    pub(super) label: Option<String>,
    pub(super) runs: Runs,
    /// Whether its step's output becomes the run's summary.
    pub(super) summary: bool,
    /// The path of the field of its step's output that it reports, and the
    /// selector that reads it.
    pub(super) report: Option<(String, Selector)>,
}

/// What a transition runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Runs {
    Nothing,
    Tool(ToolId),
    Each(Box<Each>),
    /// The tool that a model chooses, which is one of these (R-MACH-010).
    Chosen(BTreeMap<String, ToolId>),
}

/// A `for_each` (R-MACH-016).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Each {
    pub(super) items: Selector,
    /// The name an element is bound to.
    pub(super) binding: String,
    pub(super) action: ElementAction,
    pub(super) failure: Failure,
    pub(super) continue_on: Vec<String>,
    pub(super) abort_on: Vec<String>,
    pub(super) join: Join,
}

/// What runs for an element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ElementAction {
    Tool(ToolId),
    /// The tool that the value of the element's field names (R-MACH-018).
    Dispatch {
        field: String,
        actions: BTreeMap<String, ToolId>,
    },
}

/// Where a `for_each` goes on, and with which signal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Join {
    pub(super) next: String,
    pub(super) label: Option<String>,
    pub(super) all_success: String,
    pub(super) failed: String,
    pub(super) empty: String,
    /// What `collect_all` raises when some elements failed.
    pub(super) partial: Option<String>,
}

/// A checked agent, read for the loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Program {
    pub(super) initial: String,
    /// The terminal states, each with its `run_status`.
    terminal: BTreeMap<String, Status>,
    routes: Vec<Route>,
    /// The number of each transition, by its state and its signal.
    by_state: BTreeMap<String, BTreeMap<String, RouteId>>,
    tools: Vec<Runnable>,
    types: BTreeMap<String, Located<TypeDecl>>,
    pub(super) max_iterations: u64,
    pub(super) command_timeout: Duration,
    /// The most time of the whole run, when it has a limit.
    pub(super) max_duration: Option<Duration>,
    /// The most tokens of a run with a model, when it has a limit.
    pub(super) max_tokens: Option<i64>,
    pub(super) summary_signal: Option<String>,
}

impl Program {
    /// Reads what the loop needs of a checked agent.
    pub(super) fn new(agent: Agent) -> Result<Self, EngineError> {
        let machine = &agent.machine;
        unsupported(&agent)?;
        let choices = Choices::new(&agent)?;
        let mut tools = Vec::new();
        let mut named = BTreeMap::new();
        for (name, tool) in &agent.tools {
            named.insert(name.as_str(), ToolId(tools.len()));
            tools.push(Runnable {
                runner: Runner::new(&tool.value, &agent, &choices)?,
                declared: tool.value.clone(),
                cap: cap(&tool.value)?,
            });
        }
        chat::agree(&agent, &choices, |name| {
            match &tools[named.get(name)?.0].runner {
                Runner::Chat(chat) => chat.manifest_state(),
                _ => None,
            }
        })?;
        let mut routes = Vec::new();
        let mut by_state: BTreeMap<String, BTreeMap<String, RouteId>> = BTreeMap::new();
        for transition in &machine.transitions {
            let transition = &transition.value;
            let leaving = by_state.entry(transition.state.value.clone()).or_default();
            leaving.insert(transition.signal.value.clone(), RouteId(routes.len()));
            routes.push(route(transition, &named, &choices)?);
        }
        let budget = machine.budget.as_ref().map(|budget| &budget.value);
        let (max_iterations, command_timeout) = limits(budget)?;
        let program = Self {
            initial: text(machine.initial_state.as_ref()).ok_or(Incomplete("initial state"))?,
            terminal: terminal(machine)?,
            routes,
            by_state,
            tools,
            max_iterations,
            command_timeout,
            max_duration: max_duration(budget)?,
            max_tokens: budget
                .and_then(|budget| budget.max_tokens.as_ref())
                .filter(|most| most.value > 0)
                .map(|most| i64::try_from(most.value).unwrap_or(i64::MAX)),
            summary_signal: text(machine.summary_signal.as_ref()),
            types: agent.types,
        };
        let too_long = program.run().find_map(|tool| {
            let own = tool.runner.limit().filter(|own| *own >= command_timeout)?;
            Some(EngineError::Limit {
                tool: tool.declared.name.value.clone(),
                own: duration::write(own),
                limit: duration::write(command_timeout),
            })
        });
        too_long.map_or(Ok(program), Err)
    }

    /// Returns the profiles of the children its transitions start. A tool that
    /// none of them runs starts no child.
    pub(super) fn children(&self) -> BTreeSet<&str> {
        let children = self.run().filter_map(|tool| match &tool.runner {
            Runner::Child(child) => Some(child.profile()),
            _ => None,
        });
        children.collect()
    }

    /// Returns each tool that a transition runs, as often as one does.
    fn run(&self) -> impl Iterator<Item = &Runnable> {
        let tools = self.routes.iter().flat_map(|route| match &route.runs {
            Runs::Nothing => Vec::new(),
            Runs::Tool(tool) => vec![*tool],
            Runs::Each(each) => each.action.tools(),
            Runs::Chosen(tools) => tools.values().copied().collect(),
        });
        tools.map(|tool| self.tool(tool))
    }

    /// Returns the status a run has that ends in `state`, when it is terminal.
    pub(super) fn ends(&self, state: &str) -> Option<Status> {
        self.terminal.get(state).copied()
    }

    /// Returns the transition that leaves `state` on `signal`.
    pub(super) fn leaving(&self, state: &str, signal: &str) -> Option<RouteId> {
        self.by_state.get(state)?.get(signal).copied()
    }

    pub(super) fn route(&self, RouteId(number): RouteId) -> &Route {
        &self.routes[number]
    }

    pub(super) fn tool(&self, ToolId(number): ToolId) -> &Runnable {
        &self.tools[number]
    }

    /// Returns the name of a tool.
    pub(super) fn name(&self, tool: ToolId) -> &str {
        &self.tool(tool).declared.name.value
    }

    /// Returns the tool of `tools` that a model chose, or why it is none.
    pub(super) fn choice(
        &self,
        tools: &BTreeMap<String, ToolId>,
        name: &str,
    ) -> Result<ToolId, String> {
        tools.get(name).copied().ok_or_else(|| {
            let quoted = go::quoted(name);
            if self.named(name).is_some() {
                format!("tool {quoted} is not available for dynamic dispatch")
            } else {
                format!("no builder for tool {quoted}")
            }
        })
    }

    /// Returns the most lines a model is told of what the tool `name` gave. A
    /// step may have the name of none.
    pub(super) fn cap(&self, name: &str) -> Option<usize> {
        self.named(name)?.cap
    }

    /// Returns the tool with a name. They are sorted by it.
    fn named(&self, name: &str) -> Option<&Runnable> {
        let by_name = |tool: &Runnable| tool.declared.name.value.as_str().cmp(name);
        let number = self.tools.binary_search_by(by_name).ok()?;
        self.tools.get(number)
    }

    pub(super) fn types(&self) -> Types<'_> {
        Types::of_agent(&self.types)
    }
}

/// Refuses each part of Loom that the engine does not run and that is no
/// transition's own.
fn unsupported(agent: &Agent) -> Result<(), EngineError> {
    let machine = &agent.machine;
    let rollback = machine
        .on_failure
        .as_ref()
        .and_then(|policy| policy.value.rollback.as_ref())
        .is_some_and(|rollback| rollback.value);
    let parts = [
        (rollback, "on_failure with rollback"),
        (
            machine.resume_signal.is_some(),
            "a machine that suspends for an approval",
        ),
        (
            !agent.profile.action_channels.is_empty(),
            "an action that action_channels moves to a channel",
        ),
    ];
    match parts.into_iter().find(|(used, _)| *used) {
        Some((_, part)) => Err(Unsupported(part)),
        None => Ok(()),
    }
}

/// Returns the most lines of a tool's output that a model is told, when it has
/// such a limit (srd024-the-tool-kinds R7.3). agent-kernel holds only a program's
/// output to it here: `file_find` cuts its own, and no other builtin has one.
fn cap(tool: &Tool) -> Result<Option<usize>, EngineError> {
    let refused = |_| EngineError::OutputCap(tool.name.value.clone());
    let most = lines::most(tool.output_cap()).map_err(refused)?;
    Ok(most.filter(|_| matches!(tool.kind, Some(ToolKind::Exec(_)))))
}

fn route(
    transition: &Transition,
    tools: &BTreeMap<&str, ToolId>,
    choices: &Choices,
) -> Result<Route, EngineError> {
    if transition.expect.is_some() {
        return Err(Unsupported("a transition with expect"));
    }
    let action = transition.action.as_ref().map(|action| &action.value);
    let named = match action {
        Some(Action::Tool(name)) => Some(tool(name, tools)?),
        Some(Action::Chosen) | None => None,
    };
    let runs = match (&transition.for_each, named) {
        (Some(_), None) if action == Some(&Action::Chosen) => {
            return Err(Unsupported(
                "a for_each over $tool, the tool a model chooses",
            ));
        }
        (Some(each), named) => Runs::Each(Box::new(self::each(&each.value, named, tools)?)),
        (None, Some(tool)) => Runs::Tool(tool),
        (None, None) if action == Some(&Action::Chosen) => {
            let chosen = choices.at(&transition.next.value);
            let chosen = chosen.map(|name| Ok((name.to_owned(), tool(name, tools)?)));
            Runs::Chosen(chosen.collect::<Result<_, _>>()?)
        }
        (None, None) => Runs::Nothing,
    };
    let report = match &transition.report_output {
        None => None,
        Some(report) => match report.value.text() {
            Some("") => None,
            text => Some(text.and_then(Selector::previous).ok_or_else(|| {
                EngineError::ReportOutput {
                    state: transition.state.value.clone(),
                    signal: transition.signal.value.clone(),
                }
            })?),
        },
    };
    Ok(Route {
        next: transition.next.value.clone(),
        label: text(transition.label.as_ref()),
        runs,
        summary: transition.summary.as_ref().is_some_and(|s| s.value),
        report,
    })
}

fn each(
    each: &ForEach,
    action: Option<ToolId>,
    tools: &BTreeMap<&str, ToolId>,
) -> Result<Each, EngineError> {
    let parts = [
        (
            each.mode.as_ref().map(|mode| mode.value) == Some(Mode::Parallel),
            "for_each with mode parallel",
        ),
        (each.body.is_some(), "for_each with body"),
        (each.order.is_some(), "for_each with order"),
    ];
    if let Some((_, part)) = parts.into_iter().find(|(used, _)| *used) {
        return Err(Unsupported(part));
    }
    let action = match (action, &each.dispatch) {
        (Some(tool), _) => ElementAction::Tool(tool),
        (None, Some(dispatch)) => {
            let rows = dispatch.value.actions.iter();
            let actions =
                rows.map(|row| Ok((row.kind.value.clone(), tool(&row.tool.value, tools)?)));
            ElementAction::Dispatch {
                field: text(dispatch.value.field.as_ref()).ok_or(Incomplete("dispatch field"))?,
                actions: actions.collect::<Result<_, _>>()?,
            }
        }
        (None, None) => return Err(Incomplete("action for a for_each")),
    };
    let signals = |signals: &[Located<String>]| signals.iter().map(|s| s.value.clone()).collect();
    let join = each
        .join
        .as_ref()
        .ok_or(Incomplete("join for a for_each"))?;
    let join = &join.value;
    let signal =
        |signal: &Option<Located<String>>| text(signal.as_ref()).ok_or(Incomplete("join signal"));
    let items = each
        .items
        .as_ref()
        .ok_or(Incomplete("items for a for_each"))?;
    Ok(Each {
        items: Selector::declared(&items.value),
        binding: text(each.binding.as_ref()).ok_or(Incomplete("name for an element"))?,
        action,
        failure: each.failure.as_ref().map_or(Failure::FailFast, |f| f.value),
        continue_on: signals(&each.continue_on),
        abort_on: signals(&each.abort_on),
        join: Join {
            next: text(join.next.as_ref()).ok_or(Incomplete("state for a join"))?,
            label: text(join.label.as_ref()),
            all_success: signal(&join.all_success)?,
            failed: signal(&join.failed)?,
            empty: signal(&join.empty)?,
            partial: text(join.partial.as_ref()),
        },
    })
}

fn tool(name: &str, tools: &BTreeMap<&str, ToolId>) -> Result<ToolId, EngineError> {
    tools
        .get(name)
        .copied()
        .ok_or_else(|| EngineError::Action(name.to_owned()))
}

/// Returns the machine's terminal states, each with its status.
fn terminal(machine: &Machine) -> Result<BTreeMap<String, Status>, EngineError> {
    let mut terminal = BTreeMap::new();
    for state in &machine.states {
        let Some(word) = &state.value.run_status else {
            continue;
        };
        let status = Status::parse(&word.value).ok_or(Unsupported(
            "a run_status that is none of succeeded, failed, budget_exceeded, and cancelled",
        ))?;
        terminal.insert(state.value.name.value.clone(), status);
    }
    Ok(terminal)
}

/// Returns the most iterations of a run and the most time of an action.
fn limits(budget: Option<&Budget>) -> Result<(u64, Duration), EngineError> {
    let iterations = budget.and_then(|budget| budget.max_iterations.as_ref());
    let iterations = iterations.map(|most| most.value).filter(|most| *most > 0);
    let timeout = budget.and_then(|budget| budget.command_timeout.as_ref());
    let timeout = timeout.and_then(|timeout| duration::parse(&timeout.value));
    Ok((
        iterations.ok_or(EngineError::Budget("max_iterations"))?,
        timeout.ok_or(EngineError::Budget("command_timeout"))?,
    ))
}

/// Returns the most time of a whole run, when the machine bounds it. A value
/// that is no positive duration refuses the machine (srd023-the-run R4.10).
fn max_duration(budget: Option<&Budget>) -> Result<Option<Duration>, EngineError> {
    let Some(written) = budget.and_then(|budget| budget.max_duration.as_ref()) else {
        return Ok(None);
    };
    let most = duration::parse(&written.value);
    most.map(Some).ok_or(EngineError::Budget("max_duration"))
}

fn text(text: Option<&Located<String>>) -> Option<String> {
    text.map(|text| text.value.clone())
}

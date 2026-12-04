// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The two programs a word runs on, and everything that differs between them.
//!
//! `agent-kernel` and `caramel-oxide` take the same flags for a run (srd023-the-run
//! R1). They differ in how they are asked for a run's transitions and in how
//! they write them (R1.6), and no other module of the comparison knows which of
//! them it has before it.

use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::record::Started;
use crate::version;

/// The flag that asks `agent-kernel` for its trace, which holds the transitions.
const TRACE_FLAG: &str = "--otel-log-file";

/// The flag that asks `caramel-oxide` for its record (srd023-the-run R7.3).
const RECORD_FLAG: &str = "--record";

/// The flag that names the program a `self_invoke` step starts (srd023-the-run
/// R1.5).
const CHILD_FLAG: &str = "--child-agent-binary";

/// The flag without which a `caramel-oxide` refuses a word with a model. It is for
/// tests and the comparison, so no help names it, and it goes away with the refusal
/// (st036-every-word-the-same R1.5).
const MODEL_FLAG: &str = "--allow-model";

/// What the lines of standard error say that `TRACE_FLAG` adds.
const TRACE_NOTICE: &str = "telemetry: ";

/// The span of `agent-kernel`'s trace that is a run, by the start of its name.
const RUN_SPAN: &str = "invoke_agent ";

/// The event of that span that is one transition.
const TRANSITION_EVENT: &str = "state.transition";

/// One program that runs words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Engine {
    /// The program's absolute path.
    pub program: PathBuf,
    /// The program's name and version, as `--version` prints them.
    pub version: String,
    dialect: Dialect,
    /// Whether it knows [`MODEL_FLAG`].
    #[serde(default)]
    takes_model_flag: bool,
}

/// Which of the two programs an engine is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Dialect {
    AgentKernel,
    CaramelOxide,
}

/// One transition of a run: the state, the signal that arrived, and the next
/// state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    pub state: String,
    pub signal: String,
    pub next: String,
}

impl fmt::Display for Transition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} on {} to {}", self.state, self.signal, self.next)
    }
}

impl Engine {
    /// Asks the program which engine it is, with `--version` (srd023-the-run
    /// R1.8).
    ///
    /// # Errors
    ///
    /// Returns an error when the program does not run, or names neither engine.
    pub fn at(program: &Path) -> Result<Self> {
        let program = program
            .canonicalize()
            .with_context(|| format!("no engine at {}", program.display()))?;
        let line = version::of(&program)?;
        let dialect = match line.split(' ').next() {
            Some("agent-kernel") => Dialect::AgentKernel,
            Some("caramel-oxide") => Dialect::CaramelOxide,
            _ => bail!(
                "{} --version says {line:?}, and the comparison knows agent-kernel and \
                 caramel-oxide",
                program.display()
            ),
        };
        // `agent-kernel version v1 (commit c, built b)` is the name and `v1`.
        let version = line
            .split(" (")
            .next()
            .unwrap_or(&line)
            .replace(" version ", " ");
        // Every flag is read before one of them acts, so one that the program does
        // not know ends it here (srd023-the-run R1.1).
        let takes_model_flag = dialect == Dialect::CaramelOxide
            && Command::new(&program)
                .args([MODEL_FLAG, "--version"])
                .stdin(Stdio::null())
                .output()
                .with_context(|| format!("running {} {MODEL_FLAG}", program.display()))?
                .status
                .success();
        Ok(Self {
            program,
            version,
            dialect,
            takes_model_flag,
        })
    }

    /// The flags that make the engine write a run's transitions to `file`.
    pub fn transition_flags(&self, file: &Path) -> [OsString; 2] {
        let flag = match self.dialect {
            Dialect::AgentKernel => TRACE_FLAG,
            Dialect::CaramelOxide => RECORD_FLAG,
        };
        [flag.into(), file.into()]
    }

    /// The flag that lets the engine run a word with a model, where it needs one.
    /// It is there for a word without one too, which can start such a word.
    pub fn model_flag(&self, started: &Started) -> Option<&'static str> {
        (self.takes_model_flag && !started.has(MODEL_FLAG)).then_some(MODEL_FLAG)
    }

    /// The flags that make the engine start a child run through `wrapper`, when
    /// `started` does not say which program a child is.
    ///
    /// `agent-kernel` needs none, since it starts the `agent-kernel` that is first
    /// on the `PATH`. `caramel-oxide` starts itself (srd024-the-tool-kinds R4.1),
    /// and a child would then leave no record.
    pub fn child_flags(&self, started: &Started, wrapper: &Path) -> Vec<OsString> {
        match self.dialect {
            Dialect::CaramelOxide if started.value(CHILD_FLAG).is_none() => {
                vec![CHILD_FLAG.into(), wrapper.into()]
            }
            Dialect::AgentKernel | Dialect::CaramelOxide => Vec::new(),
        }
    }

    /// Whether a line of standard error is there only because of
    /// [`Self::transition_flags`], so that it is no part of the run.
    pub fn is_notice_of_the_flags(&self, line: &str) -> bool {
        match self.dialect {
            // The line begins with the date and the time.
            Dialect::AgentKernel => line
                .splitn(3, ' ')
                .nth(2)
                .is_some_and(|rest| rest.starts_with(TRACE_NOTICE)),
            Dialect::CaramelOxide => false,
        }
    }

    /// Reads the transitions, in order, from what the engine wrote for
    /// [`Self::transition_flags`].
    ///
    /// # Errors
    ///
    /// Returns an error when a whole line is not what the engine writes. A last
    /// line without its newline is a run that was stopped, and is left out.
    pub fn transitions(&self, written: &str) -> Result<Vec<Transition>> {
        let mut transitions = Vec::new();
        for line in written
            .split_inclusive('\n')
            .filter_map(|line| line.strip_suffix('\n'))
            .filter(|line| !line.trim().is_empty())
        {
            let entry: Value = serde_json::from_str(line)
                .with_context(|| format!("{} wrote a line that is no JSON", self.version))?;
            match self.dialect {
                Dialect::AgentKernel => transitions.extend(of_span(&entry)?),
                Dialect::CaramelOxide => transitions.extend(of_entry(&entry)?),
            }
        }
        Ok(transitions)
    }
}

/// The transitions of one line of `agent-kernel`'s trace: the events of a
/// run's span, and none of any other line.
fn of_span(line: &Value) -> Result<Vec<Transition>> {
    let is_run = line["Name"]
        .as_str()
        .is_some_and(|name| name.starts_with(RUN_SPAN));
    if !is_run {
        return Ok(Vec::new());
    }
    line["Events"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|event| event["Name"] == TRANSITION_EVENT)
        .map(|event| {
            let attribute = |key: &str| {
                event["Attributes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|attribute| attribute["Key"] == key)
                    .and_then(|attribute| attribute["Value"]["Value"].as_str())
                    .map(str::to_owned)
                    .with_context(|| format!("a {TRANSITION_EVENT} event without {key}"))
            };
            Ok(Transition {
                state: attribute("from_state")?,
                signal: attribute("signal")?,
                next: attribute("to_state")?,
            })
        })
        .collect()
}

/// The transition of one entry of `caramel-oxide`'s record, which is of the type
/// `transition` (srd023-the-run R7.1, R7.3), and none for any other entry.
fn of_entry(entry: &Value) -> Result<Option<Transition>> {
    if entry["type"] != "transition" {
        return Ok(None);
    }
    let field = |name: &str| {
        entry[name]
            .as_str()
            .map(str::to_owned)
            .with_context(|| format!("a transition entry without {name}"))
    };
    Ok(Some(Transition {
        state: field("state")?,
        signal: field("signal")?,
        next: field("next")?,
    }))
}

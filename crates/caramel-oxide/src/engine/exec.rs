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

//! `exec`: the effect of a tool that runs a program, and the signal and the
//! output the program's end gives (srd024-the-tool-kinds R1).
//!
//! The core starts nothing. [`ExecTool::request`] builds the whole effect from
//! the declaration and the steps of the run, a host performs it, and
//! [`ExecTool::decide`] reads the [`ExecEnd`] the host gives back.

use std::collections::BTreeMap;
use std::time::Duration;

use thiserror::Error;

use crate::check::{Types, body};
use crate::model::{Exec, Located, Tool, TypeDecl};

use super::argv::{Argv, Fault, InputError, text};
use super::json;
use super::log::{Decided, StepLog};
use super::selector::Selector;
use super::signal::{TOOL_DONE, TOOL_FAILED};

const GIT_REPO: &str = "git_repo";

/// The most bytes a program is given on standard input by a tool without
/// `stdin_max_bytes` (srd024-the-tool-kinds R1.5).
const STDIN_MAX: usize = 1_048_576;

/// What agent-kernel says of a held output that nothing was written to.
pub(super) const HELD: &str = "exec: WaitDelay expired before I/O complete";

/// Why an exec tool is refused when the profile is loaded. No statement of
/// Loom refuses these declarations, so the checker passes them.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ExecConfigError {
    /// A field of the tool is missing or has another type.
    #[error("field {0:?} is missing or has another type")]
    Field(&'static str),
    /// The precondition is none a host knows.
    #[error("unknown precondition {0:?}")]
    Precondition(String),
    /// `stdin_source` is no selector that names its step.
    #[error("stdin_source {0:?} must be a $from(label).path selector")]
    StdinSource(String),
    /// `stdin_max_bytes` bounds nothing.
    #[error("stdin_max_bytes must be positive and stand beside a stdin_source")]
    StdinMaxBytes,
    /// An entry of `argv` is malformed or does not fit the tool's input type.
    #[error("argv field {field:?} {why}")]
    Entry {
        /// The field the entry maps, empty when it names none.
        field: String,
        /// What is wrong with it.
        why: &'static str,
    },
}

/// The effect of an exec step, which a host performs (srd024-the-tool-kinds
/// R1.1). Its time limit is the machine's `command_timeout`, which is no part
/// of the tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecRequest {
    /// The program, a name to find on the `PATH` or a path.
    pub program: String,
    /// Its arguments, which need not be UTF-8, as an earlier output need not.
    pub arguments: Vec<Vec<u8>>,
    /// Its standard input.
    pub stdin: Vec<u8>,
    /// The directory it runs in, as it is declared, or `None` for the
    /// workspace. A relative one is relative to the workspace.
    pub directory: Option<String>,
    /// What has to hold in that directory before the program starts.
    pub precondition: Option<Precondition>,
}

/// What a host checks before it starts a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Precondition {
    /// `git rev-parse --git-dir` succeeds (srd024-the-tool-kinds R1.8).
    GitRepo,
}

/// How a program ended, or why it did not run. An output is what was written to
/// standard output and standard error, in the order it was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecEnd {
    /// The program exited.
    Exited {
        /// Its exit status.
        status: i32,
        /// What was written.
        output: Vec<u8>,
    },
    /// A signal ended the program, and its output may have been held.
    Killed {
        /// What was written.
        output: Vec<u8>,
    },
    /// The program exited, and the host ended a process it had started, which
    /// still held its output (srd024-the-tool-kinds R1.10).
    Held {
        /// The program's exit status.
        status: i32,
        /// What was written.
        output: Vec<u8>,
    },
    /// The host ended the program at the time limit.
    TimedOut,
    /// The program did not start.
    NotStarted(StartError),
    /// The directory is in no git repository.
    NotGitRepo {
        /// The directory, as the host was given it.
        directory: String,
        /// What git wrote to standard error.
        stderr: Vec<u8>,
    },
    /// Git did not start, so nothing is known of the directory.
    GitNotStarted {
        /// The directory, as the host was given it.
        directory: String,
        /// Why git did not start.
        error: StartError,
    },
}

/// Why a program did not start (srd024-the-tool-kinds R1.9).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StartError {
    /// No directory of the `PATH` holds the program.
    #[error("exec: {program:?}: executable file not found in $PATH")]
    NotFound {
        /// The program, as it was asked for.
        program: String,
    },
    /// The directory that holds the program is a relative one of the `PATH`.
    /// Which program that is would depend on where the command was started.
    #[error("exec: {program:?}: cannot run executable found relative to current directory")]
    Relative {
        /// The program, as it was asked for.
        program: String,
    },
    /// The system refused to start it, as it does in a missing directory.
    #[error("fork/exec {path}: {reason}")]
    Refused {
        /// The program's path, as it was found.
        path: String,
        /// The system's own words, such as `no such file or directory`.
        reason: String,
    },
}

/// An exec tool, read from its declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecTool {
    name: String,
    program: String,
    args: Vec<String>,
    argv: Argv,
    stdin: Option<Stdin>,
    directory: Option<String>,
    precondition: Option<Precondition>,
    rows: Vec<Row>,
    /// The signal of every end no row answers.
    /// The row of every other exit code, and of a program without one.
    default: Row,
}

/// What a tool gives its program to read.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Stdin {
    source: Selector,
    max: usize,
}

/// A row of the outcome table (R-TOOL-009).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Row {
    exit: Vec<u8>,
    signal: String,
    /// Whether the row holds the output to be JSON.
    json: bool,
}

impl ExecTool {
    /// Creates the tool that `exec`, the kind of the checked `tool`, declares.
    /// `types` are those of the [`Agent`](crate::check::Agent) it belongs to,
    /// its input type among them.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the declaration, which refuses the profile.
    pub fn new(
        tool: &Tool,
        exec: &Exec,
        types: &BTreeMap<String, Located<TypeDecl>>,
    ) -> Result<Self, ExecConfigError> {
        let types = Types::of_agent(types);
        let signature = tool.signature.as_ref().map(|signature| &signature.value);
        let input = signature
            .and_then(|signature| signature.input.as_ref())
            .and_then(|message| body(&message.value))
            .and_then(|input| types.named(input));
        let program = exec.binary.as_ref().map(|binary| binary.value.clone());
        let directory = match &exec.dir {
            None => None,
            Some(dir) => match dir.value.text() {
                Some(dir) => Some(dir.to_owned()).filter(|dir| !dir.is_empty()),
                None => return Err(ExecConfigError::Field("dir")),
            },
        };
        let precondition = exec.precondition.as_ref().map(|name| name.value.as_str());
        let precondition = match precondition {
            None | Some("") => None,
            Some(GIT_REPO) => Some(Precondition::GitRepo),
            Some(other) => return Err(ExecConfigError::Precondition(other.to_owned())),
        };
        let (rows, default) = rows(exec);
        Ok(Self {
            name: tool.name.value.clone(),
            program: program.ok_or(ExecConfigError::Field("binary"))?,
            args: exec.args.iter().map(|arg| arg.value.clone()).collect(),
            argv: Argv::new(exec.argv.as_ref(), input, &types)?,
            stdin: stdin(exec)?,
            directory,
            precondition,
            rows,
            default,
        })
    }

    /// Builds the effect of a step from the steps of `log`.
    ///
    /// # Errors
    ///
    /// Returns the end of the step when its input cannot be built. Nothing runs
    /// then, and the output is the reason.
    pub fn request(&self, log: &StepLog) -> Result<ExecRequest, Decided> {
        let args = self.args.iter().map(|arg| arg.clone().into_bytes());
        let values = self
            .argv
            .arguments(&self.name, log)
            .map_err(|error| unbuilt(&error))?;
        Ok(ExecRequest {
            program: self.program.clone(),
            arguments: args.chain(values).collect(),
            stdin: self.read_stdin(log).map_err(|error| unbuilt(&error))?,
            directory: self.directory.clone(),
            precondition: self.precondition,
        })
    }

    /// Decides how the step ended from how its program did, which ran for
    /// `limit` at the most.
    #[must_use]
    pub fn decide(&self, end: ExecEnd, limit: Duration) -> Decided {
        let name = &self.name;
        match end {
            ExecEnd::Killed { output } => self.outcome(None, output),
            ExecEnd::Held { status: 0, output } => {
                Decided::broken(without_newlines(output), format!("{name}: {HELD}"))
            }
            ExecEnd::Exited { status, output } | ExecEnd::Held { status, output } => {
                self.outcome(Some(status), output)
            }
            ExecEnd::TimedOut => Decided::timed_out(name, limit),
            ExecEnd::NotStarted(error) => Decided::broken("", format!("{name}: {error}")),
            ExecEnd::NotGitRepo { directory, stderr } => {
                let mut output = format!("not a git repository: {directory}").into_bytes();
                let reason = stderr.trim_ascii();
                if !reason.is_empty() {
                    output.extend_from_slice(b": ");
                    output.extend_from_slice(reason);
                }
                Decided::raised(TOOL_FAILED, output)
            }
            ExecEnd::GitNotStarted { directory, error } => Decided::raised(
                TOOL_FAILED,
                format!("checking git repo {directory}: {error}"),
            ),
        }
    }

    /// Returns the end the outcome table gives an exit status, or the end by a
    /// signal, which has none.
    fn outcome(&self, status: Option<i32>, output: Vec<u8>) -> Decided {
        let output = without_newlines(output);
        let code = status.and_then(|status| u8::try_from(status).ok());
        let row = code.and_then(|code| self.rows.iter().find(|row| row.exit.contains(&code)));
        let row = row.unwrap_or(&self.default);
        if !row.json {
            return Decided::raised(&row.signal, output);
        }
        if json::parse(&output).is_some() {
            return Decided::json(&row.signal, output);
        }
        // agent-kernel writes -1 for a program that a signal ended, and the number
        // at the end is its own requirement (srd024-the-tool-kinds R1.7).
        let (name, signal, code) = (&self.name, &row.signal, status.unwrap_or(-1));
        Decided::failed(format!(
            "{name}: exit {code} output is not JSON for {signal} (srd023 R8.5)"
        ))
    }

    fn read_stdin(&self, log: &StepLog) -> Result<Vec<u8>, InputError> {
        let Some(Stdin { source, max }) = &self.stdin else {
            return Ok(Vec::new());
        };
        let bytes = source.read(log).map_err(Fault::from).and_then(text);
        let checked = bytes.and_then(|bytes| match bytes.len() {
            0 => Err(Fault::Empty),
            length if length > *max => Err(Fault::TooLong {
                length,
                limit: *max,
            }),
            _ => Ok(bytes),
        });
        checked.map_err(|fault| InputError::Source {
            tool: self.name.clone(),
            reader: format!("stdin_source {:?}", source.text()),
            fault,
        })
    }
}

/// Returns the end of a step whose input cannot be built. A fault in a field of
/// the message is the tool's failure, and one in a source is the command's
/// (srd024-the-tool-kinds R1.3).
fn unbuilt(error: &InputError) -> Decided {
    let reason = error.to_string();
    match error {
        InputError::Kind { .. } | InputError::Missing(_) => Decided::raised(TOOL_FAILED, reason),
        InputError::Source { .. } => Decided::failed(reason),
    }
}

fn stdin(exec: &Exec) -> Result<Option<Stdin>, ExecConfigError> {
    let source = match &exec.stdin_source {
        None => None,
        Some(source) => match source.value.text() {
            Some(text) => Some(
                Selector::labelled(text)
                    .ok_or_else(|| ExecConfigError::StdinSource(text.to_owned()))?,
            ),
            None => return Err(ExecConfigError::Field("stdin_source")),
        },
    };
    let max = match &exec.stdin_max_bytes {
        None => None,
        Some(max) => {
            let max = max.value.integer();
            let max = max.ok_or(ExecConfigError::Field("stdin_max_bytes"))?;
            let max = usize::try_from(max).ok().filter(|max| *max > 0);
            Some(max.ok_or(ExecConfigError::StdinMaxBytes)?)
        }
    };
    match (source, max) {
        (None, None) => Ok(None),
        (None, Some(_)) => Err(ExecConfigError::StdinMaxBytes),
        (Some(source), max) => Ok(Some(Stdin {
            source,
            max: max.unwrap_or(STDIN_MAX),
        })),
    }
}

/// Returns the rows of the outcome table and its default, which without a table
/// are `ToolDone` for 0 and `ToolFailed` (R-TOOL-009).
fn rows(exec: &Exec) -> (Vec<Row>, Row) {
    let row = |exit: &[u8], signal: &str, json| Row {
        exit: exit.to_vec(),
        signal: signal.to_owned(),
        json,
    };
    let failed = row(&[], TOOL_FAILED, false);
    let Some(table) = &exec.outcomes else {
        return (vec![row(&[0], TOOL_DONE, false)], failed);
    };
    let rows = table.value.rows.iter().map(|at| {
        let at = &at.value;
        row(&at.exit.value, &at.signal.value, at.parse.is_some())
    });
    // The checker refuses a table without a default.
    let default = table.value.default.as_ref();
    let default = default.map(|at| row(&[], &at.signal.value, at.parse.is_some()));
    (rows.collect(), default.unwrap_or(failed))
}

/// Returns an output without the newlines at its end (srd024-the-tool-kinds
/// R1.6).
pub(super) fn without_newlines(mut output: Vec<u8>) -> Vec<u8> {
    while output.last() == Some(&b'\n') {
        output.pop();
    }
    output
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::super::json;
    use super::super::log::{LogStep, StepLog};
    use super::super::tests_support::exec;
    use super::{ExecConfigError, ExecEnd, ExecRequest, ExecTool, Precondition, StartError};

    const ANY: &str = "{type: object}";

    fn tool(fields: &str) -> ExecTool {
        exec(fields, ANY).expect("a tool")
    }

    const LIMIT: Duration = Duration::from_secs(90);

    /// Returns the signal and the output a program's end gives, and after a `!`
    /// what went wrong, where the output does not say it.
    fn decided(tool: &ExecTool, end: ExecEnd) -> (String, Vec<u8>) {
        let decided = tool.decide(end, LIMIT);
        let signal = decided.signal.unwrap_or("CommandError".to_owned());
        let mut output = decided.output;
        match decided.error {
            Some(error) if error.as_bytes() != output => {
                output.extend(format!("!{error}").into_bytes());
            }
            _ => {}
        }
        (signal, output)
    }

    fn exited(status: i32, output: &[u8]) -> ExecEnd {
        ExecEnd::Exited {
            status,
            output: output.to_owned(),
        }
    }

    #[test]
    fn the_request_is_the_whole_effect() {
        let full = exec(
            "args: [-c, \"cat\", $from(seed).f, \"{{f}}\"], dir: /, precondition: git_repo, \
             stdin_source: $from(seed).$, stdin_max_bytes: 10, output_cap: 2, \
             argv: [{field: f, positional: true, source: $from(seed).f}],",
            "{type: object, properties: {f: {type: string}}}",
        );
        let request = full
            .expect("a tool")
            .request(&StepLog::new(Some(br#"{"f":"v"}"#)));
        let arguments = ["-c", "cat", "$from(seed).f", "{{f}}", "v"];
        assert_eq!(
            request,
            Ok(ExecRequest {
                program: "sh".to_owned(),
                arguments: arguments.map(Into::into).to_vec(),
                stdin: br#"{"f":"v"}"#.to_vec(),
                directory: Some("/".to_owned()),
                precondition: Some(Precondition::GitRepo),
            })
        );
        let bare = tool("").request(&StepLog::default()).expect("a request");
        assert_eq!((bare.stdin, bare.directory), (Vec::new(), None));
        assert!(bare.arguments.is_empty() && bare.precondition.is_none());
    }

    #[test]
    fn standard_input_is_a_text_with_something_in_it_within_its_limit() {
        let read = |request: &[u8], source: &str, max: &str| {
            let tool = tool(&format!("stdin_source: $from(seed).{source}, {max}"));
            match tool.request(&StepLog::new(Some(request))) {
                Ok(request) => format!("{:?}", json::text(&request.stdin)),
                Err(decided) => {
                    assert_eq!(decided.signal, None);
                    json::text(&decided.output).into_owned()
                }
            }
        };
        let start = r#"a: resolve exec input: stdin_source "$from(seed).x""#;
        for (request, want) in [
            (r#"{"x": "v\n"}"#, r#""v\n""#.to_owned()),
            (
                r#"{"x": ""}"#,
                format!("{start} resolved to an empty string"),
            ),
            (
                r#"{"x": 3}"#,
                format!("{start} resolved to float64, want string"),
            ),
            (
                r#"{"x": null}"#,
                format!("{start} resolved to <nil>, want string"),
            ),
            (
                r#"{"x": {}}"#,
                format!("{start} resolved to map[string]interface {{}}, want string"),
            ),
            (
                r#"{"y": 1}"#,
                format!(
                    r#"{start}: selector "$from(seed).x": path "x" not found in step "seed" output"#
                ),
            ),
        ] {
            assert_eq!(read(request.as_bytes(), "x", ""), want, "{request}");
        }
        let limit = 1_048_576;
        assert_eq!(read(&vec![b'x'; limit], "$", "").len(), limit + 2);
        assert_eq!(
            read(&vec![b'x'; limit + 1], "$", ""),
            r#"a: resolve exec input: stdin_source "$from(seed).$" is 1048577 bytes, exceeds limit 1048576"#
        );
        assert_eq!(
            read(b"12345", "$", "stdin_max_bytes: 4,"),
            r#"a: resolve exec input: stdin_source "$from(seed).$" is 5 bytes, exceeds limit 4"#
        );
        assert_eq!(read(b"12345", "$", "stdin_max_bytes: 5,"), r#""12345""#);
    }

    #[test]
    fn bytes_that_are_no_utf_8_go_from_an_output_to_the_next_program() {
        let first = tool("").decide(exited(0, b"a\xffb\n"), LIMIT);
        let mut log = StepLog::default();
        log.push(LogStep {
            tool: "a".to_owned(),
            label: None,
            signal: first.signal.expect("a signal"),
            output: first.output,
        });
        let next = exec(
            "stdin_source: $from(a).$, argv: [{field: f, positional: true, source: $from(a).$}],",
            "{type: object, properties: {f: {type: string}}}",
        );
        let request = next.expect("a tool").request(&log).expect("a request");
        assert_eq!(request.stdin, b"a\xffb");
        assert_eq!(request.arguments, [b"a\xffb"]);
    }

    #[test]
    fn the_exit_status_gives_the_signal_and_the_output_loses_its_last_newlines() {
        let plain = tool("");
        let table = tool(
            "outcomes: [{exit: [0, 3], signal: Parsed, parse: json}, {exit: 4, signal: Quiet}, \
             {default: Other}],",
        );
        let cases = [
            (&plain, exited(0, b" a \n \n\n"), "ToolDone", " a \n "),
            (&plain, exited(0, b"a\r\n"), "ToolDone", "a\r"),
            (&plain, exited(1, b"\n"), "ToolFailed", ""),
            (&plain, exited(-1, b""), "ToolFailed", ""),
            (&table, exited(0, b"{\"b\": 1} \n"), "Parsed", "{\"b\": 1} "),
            (&table, exited(3, b"null"), "Parsed", "null"),
            (
                &table,
                exited(0, b""),
                "CommandError",
                "a: exit 0 output is not JSON for Parsed (srd023 R8.5)",
            ),
            (
                &table,
                exited(3, b"{} x\n"),
                "CommandError",
                "a: exit 3 output is not JSON for Parsed (srd023 R8.5)",
            ),
            (&table, exited(4, b"no\n"), "Quiet", "no"),
            (&table, exited(5, b"no\n"), "Other", "no"),
        ];
        for (tool, end, signal, output) in cases {
            let what = format!("{end:?}");
            let want = (signal.to_owned(), output.into());
            assert_eq!(decided(tool, end), want, "{what}");
        }
        let killed = |tool| {
            let output = b"t\n".to_vec();
            decided(tool, ExecEnd::Killed { output })
        };
        assert_eq!(killed(&plain), ("ToolFailed".to_owned(), b"t".to_vec()));
        assert_eq!(killed(&table), ("Other".to_owned(), b"t".to_vec()));
    }

    // agent-kernel v0.20261203.0 gave each of these ends.
    #[test]
    fn the_default_row_may_parse_the_output() {
        let tool = tool("outcomes: [{exit: 1, signal: Quiet}, {default: Parsed, parse: json}],");
        let killed = |output: &[u8]| ExecEnd::Killed {
            output: output.to_vec(),
        };
        for (end, signal, output) in [
            (exited(0, b"{\"b\": 1}\n"), "Parsed", "{\"b\": 1}"),
            (killed(b"{}\n"), "Parsed", "{}"),
            (exited(1, b"no\n"), "Quiet", "no"),
            (
                exited(3, b"no\n"),
                "CommandError",
                "a: exit 3 output is not JSON for Parsed (srd023 R8.5)",
            ),
            (
                killed(b"no\n"),
                "CommandError",
                "a: exit -1 output is not JSON for Parsed (srd023 R8.5)",
            ),
        ] {
            let what = format!("{end:?}");
            assert_eq!(
                decided(&tool, end),
                (signal.to_owned(), output.into()),
                "{what}"
            );
        }
    }

    #[test]
    fn a_held_output_fails_the_step_of_a_program_that_succeeded() {
        let table = tool("outcomes: [{exit: [0, 1], signal: Found}, {default: Other}],");
        for (status, written, signal, output) in [
            (
                0,
                "hi\n\n",
                "CommandError",
                "hi!a: exec: WaitDelay expired before I/O complete",
            ),
            (
                0,
                "\n",
                "CommandError",
                "!a: exec: WaitDelay expired before I/O complete",
            ),
            (1, "hi\n", "Found", "hi"),
            (2, "hi\n", "Other", "hi"),
        ] {
            let end = ExecEnd::Held {
                status,
                output: written.into(),
            };
            let want = (signal.to_owned(), output.into());
            assert_eq!(decided(&table, end), want, "{status} {written:?}");
        }
    }

    #[test]
    fn a_program_that_did_not_run_says_why() {
        let tool = tool("outcomes: [{exit: 0, signal: Found}, {default: Other}],");
        let missing = || StartError::NotFound {
            program: "git".to_owned(),
        };
        let refused = || StartError::Refused {
            path: "/bin/sh".to_owned(),
            reason: "no such file or directory".to_owned(),
        };
        let not_repo = |stderr: &str| ExecEnd::NotGitRepo {
            directory: "/w".to_owned(),
            stderr: stderr.into(),
        };
        let unchecked = |error| ExecEnd::GitNotStarted {
            directory: "/w".to_owned(),
            error,
        };
        for (end, signal, output) in [
            (
                ExecEnd::TimedOut,
                "CommandError",
                "timeout: a!timeout executing a after 1m30s",
            ),
            (
                ExecEnd::NotStarted(missing()),
                "CommandError",
                r#"!a: exec: "git": executable file not found in $PATH"#,
            ),
            (
                ExecEnd::NotStarted(refused()),
                "CommandError",
                "!a: fork/exec /bin/sh: no such file or directory",
            ),
            (
                not_repo("fatal: not a git repository\n"),
                "ToolFailed",
                "not a git repository: /w: fatal: not a git repository",
            ),
            (not_repo(" \n"), "ToolFailed", "not a git repository: /w"),
            (
                unchecked(missing()),
                "ToolFailed",
                r#"checking git repo /w: exec: "git": executable file not found in $PATH"#,
            ),
            (
                unchecked(refused()),
                "ToolFailed",
                "checking git repo /w: fork/exec /bin/sh: no such file or directory",
            ),
        ] {
            let what = format!("{end:?}");
            let want = (signal.to_owned(), output.into());
            assert_eq!(decided(&tool, end), want, "{what}");
        }
    }

    #[test]
    fn a_declaration_no_statement_refuses_is_refused_before_a_run() {
        for (fields, want) in [
            ("dir: [a],", ExecConfigError::Field("dir")),
            (
                "precondition: wat,",
                ExecConfigError::Precondition("wat".to_owned()),
            ),
            (
                "stdin_source: $.x,",
                ExecConfigError::StdinSource("$.x".to_owned()),
            ),
            (
                "stdin_source: \"\",",
                ExecConfigError::StdinSource(String::new()),
            ),
            (
                "stdin_source: $from(a).$, stdin_max_bytes: \"10\",",
                ExecConfigError::Field("stdin_max_bytes"),
            ),
            (
                "stdin_source: $from(a).$, stdin_max_bytes: 0,",
                ExecConfigError::StdinMaxBytes,
            ),
            ("stdin_max_bytes: 10,", ExecConfigError::StdinMaxBytes),
            ("argv: {a: b},", ExecConfigError::Field("argv")),
        ] {
            assert_eq!(exec(fields, ANY), Err(want), "{fields}");
        }
        for fields in ["dir: \"\",", "dir: ,", "precondition: \"\",", "argv: [],"] {
            assert_eq!(exec(fields, ANY), exec("", ANY), "{fields}");
        }
    }
}

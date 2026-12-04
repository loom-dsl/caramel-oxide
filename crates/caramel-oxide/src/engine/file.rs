// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! `file_read`, `file_write`, `file_edit`, and `file_find`: the effect of a tool
//! that works on files, and the signal and the text of each end
//! (srd024-the-tool-kinds R10).
//!
//! The core opens nothing and knows no directory. [`FileTool::request`] says what
//! is to be done, a host does it inside the workspace, and [`FileTool::decide`]
//! reads the [`FileEnd`] the host gives back: the bytes, the names, and what the
//! system refused. Every text of a step is made here, and its words are
//! agent-kernel's, because a model reads them.

use std::time::Duration;

use thiserror::Error;

use crate::model::{Located, Value as Declared};

use super::argv::whole;
use super::exec::{ExecEnd, HELD, without_newlines};
use super::json::{self, Value};
use super::lines;
use super::log::{Decided, StepLog};

const TOOL_DONE: &str = "ToolDone";
const TOOL_FAILED: &str = "ToolFailed";
const EDIT_DONE: &str = "EditDone";

/// The fields of the messages.
const PATH: &str = "path";
const QUERY: &str = "query";

/// How many bytes of a file say whether it is a text (R10.4).
const HEAD: usize = 512;

/// The most lines of a file that `file_edit` shows when it finds nothing in it
/// (R10.6).
const SHOWN: usize = 100;

/// The most lines `file_find` gives without an `output_cap` (R10.7).
const FOUND: usize = 200;

/// The program that searches.
const RG: &str = "rg";

/// Its arguments before the query. `--regexp` is a departure from agent-kernel,
/// which gives the query alone, so that one that begins with `-` is an option of
/// `rg`: `--pre=sh` ran a file that the model had written (R10.7). It is here and
/// nowhere else.
const SEARCH: [&str; 3] = ["--no-heading", "--line-number", "--regexp"];

/// What `file_find` says after an exit status that is neither 0 nor 1.
const NOT_A_GLOB: &str =
    r"Note: query uses ripgrep regex syntax, not glob. Use \.go$ to match Go files.";

/// Why a file tool is refused when the profile is loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum FileConfigError {
    /// `output_cap` is no number.
    #[error("output_cap is no number")]
    OutputCap,
}

/// The four tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// `file_read`, which shows a file.
    Read,
    /// `file_write`, which makes a file or writes over one.
    Write,
    /// `file_edit`, which replaces a text in a file.
    Edit,
    /// `file_find`, which searches the files.
    Find,
}

/// What a host does for a step of a file tool. A path is as the message has it.
/// The host takes it from the workspace, follows its links, and does nothing
/// outside the workspace (R10.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileRequest {
    /// Give back the file, or the names in a directory.
    Read {
        /// Where it is.
        path: String,
    },
    /// Write over the file in place, or make it and the directories above it.
    Write {
        /// Where it is.
        path: String,
        /// The whole of what it then has.
        content: String,
    },
    /// Change the file in place.
    Edit {
        /// Where it is.
        path: String,
        /// The change. It is one effect, so nothing but the host's own work is
        /// between the reading and the writing.
        edit: Edit,
    },
    /// Run a program in the workspace.
    Find {
        /// The program, a name to find on the `PATH`.
        program: String,
        /// Its arguments.
        arguments: Vec<String>,
        /// What it searches when that is not the workspace. The host gives it as
        /// the last argument, as an absolute path with its links followed.
        path: Option<String>,
    },
}

/// A text of a file, and the one that takes its place (R10.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    /// The text that is there, which is not empty.
    pub old: String,
    /// The text for its place.
    pub new: String,
}

impl Edit {
    /// Returns `content` with the new text in the place of the old one, byte for
    /// byte.
    ///
    /// # Errors
    ///
    /// Returns how often the old text is there when that is not once. Where two
    /// occurrences overlap, only the first one counts.
    pub fn apply(&self, content: &[u8]) -> Result<Vec<u8>, usize> {
        let old = self.old.as_bytes();
        let mut found = Vec::new();
        let mut from = 0;
        while let Some(at) = position(&content[from..], old) {
            found.push(from + at);
            from += at + old.len();
        }
        match found[..] {
            [at] => {
                let (before, rest) = content.split_at(at);
                Ok([before, self.new.as_bytes(), &rest[old.len()..]].concat())
            }
            _ => Err(found.len()),
        }
    }
}

/// Returns where `part` is in `text`. An empty one is nowhere.
fn position(text: &[u8], part: &[u8]) -> Option<usize> {
    if part.is_empty() {
        return None;
    }
    text.windows(part.len()).position(|window| window == part)
}

/// What became of the work of a file tool. A `file` is the name of the file
/// itself: its path with the links followed, from the workspace as the run has
/// it, which goes out of a workspace that is a link and down again. A file that
/// was made is named by its clean path instead (R10.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileEnd {
    /// The path leads to nothing that the tool may work on.
    Rejected(PathFault),
    /// For [`FileRequest::Read`]: the file was read.
    Read {
        /// Its name.
        file: Vec<u8>,
        /// All of it.
        content: Vec<u8>,
    },
    /// For [`FileRequest::Read`]: it is a directory.
    Directory {
        /// The names of what is in it, in any order, and none when it may not be
        /// listed.
        names: Vec<Vec<u8>>,
    },
    /// For [`FileRequest::Write`]: a directory is there already.
    OverDirectory {
        /// Its name.
        file: Vec<u8>,
    },
    /// For [`FileRequest::Write`] and [`FileRequest::Edit`]: the file was
    /// written.
    Written {
        /// Its name.
        file: Vec<u8>,
    },
    /// For [`FileRequest::Edit`]: the file is as it was, because the old text is
    /// not there once.
    Kept {
        /// Its name.
        file: Vec<u8>,
        /// How often the old text is there.
        occurrences: usize,
        /// All of the file.
        content: Vec<u8>,
    },
    /// For [`FileRequest::Find`]: how the program ended, whose output is what it
    /// wrote to standard output alone.
    Found(ExecEnd),
    /// The system refused a part of the work on a file that the tool may work on.
    Failed {
        /// The part.
        part: Part,
        /// What the system refused.
        fault: SystemFault,
    },
    /// The host gave the work up at the time limit.
    TimedOut,
}

/// The parts of the work on a file, in their order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// To read the file that is there. That belongs to a write too (R10.5).
    Read,
    /// To make the directories above a new file.
    MakeDirectory,
    /// To write the file.
    Write,
}

/// Why a path leads to nothing that a tool may work on (R10.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathFault {
    /// The workspace itself cannot be found.
    NoWorkspace(LinkFault),
    /// The links of the path cannot be followed to their end.
    Unresolved(LinkFault),
    /// It leads out of the workspace.
    Outside,
    /// Nothing is there.
    Missing,
}

/// Why the links of a path cannot be followed to their end.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LinkFault {
    /// A file stands in it where a directory is needed.
    #[error("not a directory")]
    NotADirectory,
    /// It has more links than agent-kernel follows, as one to itself has.
    #[error("EvalSymlinks: too many links")]
    TooManyLinks,
    /// The system refused to look.
    #[error(transparent)]
    System(#[from] SystemFault),
}

/// A call that the system refused.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{call} {path}: {reason}")]
pub struct SystemFault {
    /// The call, such as `open`.
    pub call: &'static str,
    /// The absolute path it was for.
    pub path: String,
    /// The system's own words, such as `permission denied`.
    pub reason: String,
}

/// A file tool, read from its declaration. Its `config` says nothing (R10.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileTool {
    kind: FileKind,
    /// The most lines `file_find` gives.
    most: usize,
}

/// What a step was asked for, read from the message that arrived.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Call {
    Read {
        path: String,
        raw: bool,
        first: Option<usize>,
        last: Option<usize>,
    },
    Write {
        path: String,
        content: String,
    },
    Edit {
        path: String,
        edit: Edit,
    },
    Find {
        query: String,
        path: Option<String>,
    },
}

impl FileKind {
    /// Returns the tool that the builtin `init` is, when it is one of them.
    #[must_use]
    pub fn of(init: &str) -> Option<Self> {
        Some(match init {
            "file_read" => Self::Read,
            "file_write" => Self::Write,
            "file_edit" => Self::Edit,
            "file_find" => Self::Find,
            _ => return None,
        })
    }

    /// Returns the name that stands for the tool in its texts, whatever the tool
    /// is declared as. (agent-kernel v0.20261203.0: `timeout: read` from a tool
    /// `r0`.)
    fn name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Edit => "edit",
            Self::Find => "find",
        }
    }
}

impl FileTool {
    /// Creates the tool with the `output_cap` it declares, which only `file_find`
    /// reads.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the declaration, which refuses the profile.
    pub fn new(
        kind: FileKind,
        output_cap: Option<&Located<Declared>>,
    ) -> Result<Self, FileConfigError> {
        let most = match output_cap.map(|cap| json::declared(&cap.value)) {
            None | Some(Value::Null) => None,
            Some(Value::Number(most)) => above_zero(&most),
            Some(_) => return Err(FileConfigError::OutputCap),
        };
        Ok(Self {
            kind,
            most: most.unwrap_or(FOUND),
        })
    }

    /// Builds the effect of a step from the message that arrived, which is the
    /// output of the newest step of `log`.
    ///
    /// # Errors
    ///
    /// Returns the end of the step when the message lacks a field. Nothing is
    /// done then.
    pub fn request(&self, log: &StepLog) -> Result<FileRequest, Decided> {
        Ok(match self.call(log)? {
            Call::Read { path, .. } => FileRequest::Read { path },
            Call::Write { path, content } => FileRequest::Write { path, content },
            Call::Edit { path, edit } => FileRequest::Edit { path, edit },
            Call::Find { query, path } => FileRequest::Find {
                program: RG.to_owned(),
                arguments: SEARCH
                    .map(str::to_owned)
                    .into_iter()
                    .chain([query])
                    .collect(),
                path,
            },
        })
    }

    /// Decides how the step ended from what became of its work, which took
    /// `limit` at the most. `log` is the one the request was built from. Returns
    /// `None` for an end that no work of this tool has.
    #[must_use]
    pub fn decide(&self, log: &StepLog, end: FileEnd, limit: Duration) -> Option<Decided> {
        if end == FileEnd::TimedOut {
            return Some(Decided::timed_out(self.kind.name(), limit));
        }
        match self.call(log) {
            Err(decided) => Some(decided),
            Ok(call) => match (call, end) {
                (call, FileEnd::Rejected(fault)) => Some(rejected(call.path(), &fault)),
                (call, FileEnd::Failed { part, fault }) => failed(&call, part, &fault),
                (Call::Find { .. }, FileEnd::Found(end)) => self.found(end),
                (call, end) => call.done(end),
            },
        }
    }

    /// Reads the message. A field that is no text, and for a number no number, is
    /// as none, and so is a message that is no object. The first field that is
    /// missing ends the step (R10.1).
    fn call(&self, log: &StepLog) -> Result<Call, Decided> {
        let message = log.last().and_then(|step| json::parse(&step.output));
        let message = message.unwrap_or_default();
        let text = |field| message.get(field).and_then(Value::as_str);
        let required = |field| match text(field) {
            None | Some("") => Err(missing(field)),
            Some(text) => Ok(text.to_owned()),
        };
        let number = |field| message.get(field)?.as_number().and_then(above_zero);
        Ok(match self.kind {
            FileKind::Read => Call::Read {
                path: required(PATH)?,
                raw: message.get("raw") == Some(&Value::Bool(true)),
                first: number("start_line"),
                last: number("end_line"),
            },
            FileKind::Write => Call::Write {
                path: required(PATH)?,
                // An empty content is one.
                content: text("content")
                    .ok_or_else(|| missing("content"))?
                    .to_owned(),
            },
            FileKind::Edit => Call::Edit {
                path: required(PATH)?,
                edit: Edit {
                    old: required("old_string")?,
                    new: required("new_string")?,
                },
            },
            FileKind::Find => Call::Find {
                query: required(QUERY)?,
                path: required(PATH).ok(),
            },
        })
    }

    /// Returns the end of a search from that of its program (R10.7).
    fn found(&self, end: ExecEnd) -> Option<Decided> {
        let error = |reason: &str| Decided::raised(TOOL_FAILED, format!("find error: {reason}"));
        Some(match end {
            ExecEnd::Exited { status: 0, output } => {
                Decided::raised(TOOL_DONE, lines::cut(without_newlines(output), self.most))
            }
            ExecEnd::Exited { status: 1, .. } | ExecEnd::Held { status: 1, .. } => {
                Decided::raised(TOOL_DONE, "")
            }
            ExecEnd::Held { status: 0, .. } => error(HELD),
            ExecEnd::Exited { status, output } | ExecEnd::Held { status, output } => {
                let before = format!("find failed (exit {status}): ");
                let after = format!("\n{NOT_A_GLOB}");
                Decided::raised(
                    TOOL_FAILED,
                    around(&before, &without_newlines(output), &after),
                )
            }
            // What agent-kernel says of a program without an exit status.
            ExecEnd::Killed { .. } => error("<nil>"),
            ExecEnd::NotStarted(reason) => error(&reason.to_string()),
            ExecEnd::TimedOut | ExecEnd::NotGitRepo { .. } | ExecEnd::GitNotStarted { .. } => {
                return None;
            }
        })
    }
}

impl Call {
    /// Returns the path as the message has it, which a refusal names.
    fn path(&self) -> &str {
        match self {
            Self::Read { path, .. } | Self::Write { path, .. } | Self::Edit { path, .. } => path,
            Self::Find { path, .. } => path.as_deref().unwrap_or_default(),
        }
    }

    /// Returns the end of work on a file that nothing refused.
    fn done(&self, end: FileEnd) -> Option<Decided> {
        Some(match (self, end) {
            (Self::Read { .. }, FileEnd::Read { file, content })
                if content.iter().take(HEAD).any(|byte| *byte == 0) =>
            {
                Decided::raised(
                    TOOL_FAILED,
                    around("file appears to be binary: ", &file, ""),
                )
            }
            (Self::Read { raw: true, .. }, FileEnd::Read { content, .. }) => {
                Decided::raised(TOOL_DONE, content)
            }
            (Self::Read { first, last, .. }, FileEnd::Read { content, .. }) => {
                let (first, last) = (first.unwrap_or(1), last.unwrap_or(usize::MAX));
                Decided::raised(TOOL_DONE, lines::numbered(&content, first, last))
            }
            (Self::Read { path, .. }, FileEnd::Directory { mut names }) => {
                names.sort_unstable();
                let before = format!("path is a directory, not a file: {path}\nContents: ");
                let names = names.join(&b", "[..]);
                let text = around(&before, &names, "\nUse read on a specific file.");
                Decided::raised(TOOL_FAILED, text)
            }
            (Self::Write { path, .. }, FileEnd::OverDirectory { file }) => {
                let file = json::text(&file);
                Decided::broken("", format!("write snapshot {path}: {file} is a directory"))
            }
            (Self::Write { content, .. }, FileEnd::Written { file }) => {
                let before = format!("wrote {} bytes to ", content.len());
                Decided::raised(TOOL_DONE, around(&before, &file, ""))
            }
            (Self::Edit { .. }, FileEnd::Written { file }) => {
                Decided::raised(EDIT_DONE, around("replacement applied in ", &file, ""))
            }
            (
                Self::Edit { .. },
                FileEnd::Kept {
                    file,
                    occurrences: 0,
                    content,
                },
            ) => {
                let after = "\n\nCurrent file contents:\n";
                let mut text = around("search text not found in ", &file, after);
                text.extend(lines::numbered(&content, 1, SHOWN));
                match lines::count(&content).saturating_sub(SHOWN) {
                    0 => {}
                    left_out => lines::omit(&mut text, left_out),
                }
                Decided::raised(TOOL_FAILED, text)
            }
            (
                Self::Edit { .. },
                FileEnd::Kept {
                    file, occurrences, ..
                },
            ) => {
                let before = format!("ambiguous match: {occurrences} occurrences found in ");
                Decided::raised(TOOL_FAILED, around(&before, &file, ""))
            }
            _ => return None,
        })
    }
}

/// Returns the end of a step whose path leads to nothing it may work on (R10.2).
fn rejected(path: &str, fault: &PathFault) -> Decided {
    let reason = match fault {
        PathFault::NoWorkspace(fault) => format!("cannot resolve workspace root: {fault}"),
        PathFault::Unresolved(fault) => format!("cannot resolve path {path}: {fault}"),
        PathFault::Outside => format!("path {path} is outside the workspace"),
        PathFault::Missing => format!("path not found: {path}"),
    };
    Decided::raised(TOOL_FAILED, format!("path rejected: {reason}"))
}

/// Returns the end of a step whose work the system refused. Only `file_read`
/// tells it in its output, and the other two leave it for the run's reader
/// (R10.5, R10.6).
fn failed(call: &Call, part: Part, fault: &SystemFault) -> Option<Decided> {
    let work = match (call, part) {
        (Call::Read { path, .. }, Part::Read) => {
            let text = format!("cannot read {path}: {fault}");
            return Some(Decided::raised(TOOL_FAILED, text));
        }
        (Call::Write { .. }, Part::Read) => "write snapshot",
        (Call::Write { .. }, Part::MakeDirectory) => "write mkdir",
        (Call::Write { .. }, Part::Write) => "write",
        (Call::Edit { .. }, Part::Read) => "edit read",
        (Call::Edit { .. }, Part::Write) => "edit write",
        _ => return None,
    };
    let reason = format!("{work} {}: {fault}", call.path());
    Some(Decided::broken("", reason))
}

fn missing(field: &str) -> Decided {
    Decided::raised(TOOL_FAILED, format!("missing required parameter: {field}"))
}

/// Returns a number without its fraction, or `None` when that is not above 0.
/// One that is too large is the largest one.
fn above_zero(number: &serde_json::Number) -> Option<usize> {
    let number = whole(json::float(number));
    (number > 0).then(|| usize::try_from(number).unwrap_or(usize::MAX))
}

/// Returns a text around bytes that need not be UTF-8.
fn around(before: &str, bytes: &[u8], after: &str) -> Vec<u8> {
    [before.as_bytes(), bytes, after.as_bytes()].concat()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::{Value, json};

    use crate::model::ToolKind;

    use super::super::exec::{ExecEnd, StartError};
    use super::super::json;
    use super::super::log::StepLog;
    use super::super::tests_support::declared;
    use super::{
        Edit, FileConfigError, FileEnd, FileKind, FileRequest, FileTool, LinkFault, Part,
        PathFault, SystemFault,
    };

    const LIMIT: Duration = Duration::from_secs(90);

    const READ: &str = "file_read";
    const WRITE: &str = "file_write";
    const EDIT: &str = "file_edit";
    const FIND: &str = "file_find";

    /// Creates the builtin `init` with the other `fields` of a flow mapping.
    fn configured(init: &str, fields: &str) -> Result<FileTool, FileConfigError> {
        let signature = "signature: {input: builtin.Message, emits: []}";
        let fields = format!("type: builtin, init: {init}, {signature}, {fields}");
        let (tool, _) = declared(&fields, &[("T", "{type: object}")]);
        let Some(ToolKind::Builtin(builtin)) = tool.kind else {
            panic!("a builtin tool");
        };
        let kind = FileKind::of(init).expect("a file tool");
        FileTool::new(kind, builtin.output_cap.as_ref())
    }

    fn tool(init: &str) -> FileTool {
        configured(init, "").expect("a tool")
    }

    fn log(message: &Value) -> StepLog {
        StepLog::new(Some(message.to_string().as_bytes()))
    }

    fn requested(init: &str, message: &Value) -> Result<FileRequest, String> {
        tool(init).request(&log(message)).map_err(|decided| {
            assert_eq!(decided.signal.as_deref(), Some("ToolFailed"), "{message}");
            assert_eq!(decided.error, None, "{message}");
            json::text(&decided.output).into_owned()
        })
    }

    /// Returns the signal and the output an end gives, and after a `!` what went
    /// wrong, where the output does not say it.
    fn ended(tool: &FileTool, message: &Value, end: FileEnd) -> (String, String) {
        let decided = tool.decide(&log(message), end, LIMIT);
        let decided = decided.unwrap_or_else(|| panic!("{message} has such an end"));
        let mut output = json::text(&decided.output).into_owned();
        if let Some(error) = decided.error {
            output = format!("{output}!{error}");
        }
        (decided.signal.unwrap_or("CommandError".into()), output)
    }

    fn read(content: impl Into<Vec<u8>>) -> FileEnd {
        FileEnd::Read {
            file: b"real".into(),
            content: content.into(),
        }
    }

    fn kept(occurrences: usize, content: &str) -> FileEnd {
        FileEnd::Kept {
            file: b"real".into(),
            occurrences,
            content: content.into(),
        }
    }

    fn written() -> FileEnd {
        FileEnd::Written {
            file: b"real".into(),
        }
    }

    fn exited(status: i32, output: &str) -> FileEnd {
        FileEnd::Found(ExecEnd::Exited {
            status,
            output: output.into(),
        })
    }

    fn fault() -> SystemFault {
        SystemFault {
            call: "open",
            path: "/w/real".to_owned(),
            reason: "permission denied".to_owned(),
        }
    }

    /// Returns a message that each tool takes.
    fn message() -> Value {
        json!({"path": "p", "content": "c", "old_string": "o", "new_string": "n", "query": "q"})
    }

    /// The tools with the name that stands for each in its texts.
    const TOOLS: [(&str, &str); 4] = [
        (READ, "read"),
        (WRITE, "write"),
        (EDIT, "edit"),
        (FIND, "find"),
    ];

    fn signal_and(signal: &str, output: &str) -> (String, String) {
        (signal.to_owned(), output.to_owned())
    }

    #[test]
    fn a_message_is_what_the_host_is_asked_for() {
        let path = || "./d/../p".to_owned();
        assert_eq!(
            requested(READ, &json!({"path": path(), "start_line": 2, "raw": true})),
            Ok(FileRequest::Read { path: path() })
        );
        for content in ["", "a\r\n\0"] {
            let message = json!({"path": path(), "content": content});
            let content = content.to_owned();
            let want = FileRequest::Write {
                path: path(),
                content,
            };
            assert_eq!(requested(WRITE, &message), Ok(want));
        }
        assert_eq!(
            requested(
                EDIT,
                &json!({"path": path(), "old_string": " ", "new_string": "\n"})
            ),
            Ok(FileRequest::Edit {
                path: path(),
                edit: Edit {
                    old: " ".to_owned(),
                    new: "\n".to_owned(),
                },
            })
        );
    }

    #[test]
    fn a_query_is_a_pattern_whatever_it_begins_with() {
        for (message, path) in [
            (json!({"query": "--pre=sh"}), None),
            (json!({"query": "--pre=sh", "path": ""}), None),
            (json!({"query": "--pre=sh", "path": "d"}), Some("d")),
        ] {
            let want = FileRequest::Find {
                program: "rg".to_owned(),
                arguments: ["--no-heading", "--line-number", "--regexp", "--pre=sh"]
                    .map(str::to_owned)
                    .into(),
                path: path.map(str::to_owned),
            };
            assert_eq!(requested(FIND, &message), Ok(want));
        }
    }

    #[test]
    fn the_first_field_that_is_missing_ends_the_step() {
        for (init, message, field) in [
            (READ, json!({}), "path"),
            (READ, json!({"path": ""}), "path"),
            (READ, json!({"path": 3}), "path"),
            (READ, json!({"path": null}), "path"),
            (READ, json!(["path"]), "path"),
            (READ, json!("path"), "path"),
            (WRITE, json!({"content": "c"}), "path"),
            (WRITE, json!({"path": "p"}), "content"),
            (WRITE, json!({"path": "p", "content": 3}), "content"),
            (EDIT, json!({}), "path"),
            (EDIT, json!({"path": "p"}), "old_string"),
            (
                EDIT,
                json!({"path": "p", "old_string": "", "new_string": "n"}),
                "old_string",
            ),
            (EDIT, json!({"path": "p", "old_string": "o"}), "new_string"),
            (
                EDIT,
                json!({"path": "p", "old_string": "o", "new_string": ""}),
                "new_string",
            ),
            (FIND, json!({"path": "p"}), "query"),
            (FIND, json!({"path": "p", "query": ""}), "query"),
        ] {
            let want = format!("missing required parameter: {field}");
            assert_eq!(requested(init, &message), Err(want), "{init} of {message}");
        }
        // A run without a request has no message at all.
        assert!(tool(READ).request(&StepLog::new(None)).is_err());
    }

    #[test]
    fn a_range_is_of_lines_from_1_with_both_of_its_ends() {
        let four = "a\nb\nc\n";
        for (range, want) in [
            (json!({}), "1|a\n2|b\n3|c\n4|"),
            (json!({"start_line": 2, "end_line": 3}), "2|b\n3|c"),
            (json!({"start_line": 3}), "3|c\n4|"),
            (json!({"end_line": 1}), "1|a"),
            (json!({"end_line": 9}), "1|a\n2|b\n3|c\n4|"),
            (json!({"start_line": 3, "end_line": 2}), ""),
            (json!({"start_line": 5}), ""),
            (json!({"start_line": 1e30}), ""),
            (json!({"start_line": 4, "end_line": 1e30}), "4|"),
            // As none.
            (
                json!({"start_line": 0, "end_line": -1}),
                "1|a\n2|b\n3|c\n4|",
            ),
            (
                json!({"start_line": "3", "end_line": null}),
                "1|a\n2|b\n3|c\n4|",
            ),
            (json!({"start_line": 0.9}), "1|a\n2|b\n3|c\n4|"),
            // Without the fraction.
            (json!({"start_line": 3.9, "end_line": 3.1}), "3|c"),
            // As it is, whatever the range says.
            (json!({"raw": true, "start_line": 2, "end_line": 2}), four),
            (
                json!({"raw": "true", "start_line": 2, "end_line": 2}),
                "2|b",
            ),
        ] {
            let mut message = range.clone();
            message["path"] = json!("p");
            let got = ended(&tool(READ), &message, read(four));
            assert_eq!(got, signal_and("ToolDone", want), "{range}");
        }
    }

    #[test]
    fn a_nul_in_the_first_512_bytes_is_a_binary_file() {
        let binary = signal_and("ToolFailed", "file appears to be binary: real");
        let with_nul_at = |at: usize| read([vec![b'a'; at], b"\0b".into()].concat());
        for message in [json!({"path": "p"}), json!({"path": "p", "raw": true})] {
            assert_eq!(ended(&tool(READ), &message, with_nul_at(0)), binary);
            assert_eq!(ended(&tool(READ), &message, with_nul_at(511)), binary);
            let (signal, output) = ended(&tool(READ), &message, with_nul_at(512));
            assert_eq!(signal, "ToolDone");
            assert!(output.ends_with("a\0b"), "{output}");
        }
    }

    #[test]
    fn what_is_read_keeps_its_bytes() {
        for (raw, want) in [(true, &b"\xff\xfe"[..]), (false, b"1|\xff\xfe")] {
            let log = log(&json!({"path": "p", "raw": raw}));
            let decided = tool(READ).decide(&log, read(b"\xff\xfe"), LIMIT);
            assert_eq!(decided.map(|decided| decided.output), Some(want.into()));
        }
    }

    #[test]
    fn a_directory_is_not_read_but_its_names_are_told() {
        let directory = |names: &[&str]| FileEnd::Directory {
            names: names.iter().map(|name| name.as_bytes().into()).collect(),
        };
        let path = json!({"path": "./d/"});
        for (names, told) in [
            (
                &["b", "a", "é", "B", ".h", "a.b"][..],
                ".h, B, a, a.b, b, é",
            ),
            (&[], ""),
        ] {
            let want = format!(
                "path is a directory, not a file: ./d/\nContents: {told}\n\
                 Use read on a specific file."
            );
            let got = ended(&tool(READ), &path, directory(names));
            assert_eq!(got, signal_and("ToolFailed", &want));
        }
    }

    #[test]
    fn a_path_that_leads_to_no_file_is_rejected_by_its_name() {
        let system = || LinkFault::System(fault());
        for (fault, want) in [
            (PathFault::Outside, "path p is outside the workspace"),
            (PathFault::Missing, "path not found: p"),
            (
                PathFault::Unresolved(LinkFault::NotADirectory),
                "cannot resolve path p: not a directory",
            ),
            (
                PathFault::Unresolved(LinkFault::TooManyLinks),
                "cannot resolve path p: EvalSymlinks: too many links",
            ),
            (
                PathFault::Unresolved(system()),
                "cannot resolve path p: open /w/real: permission denied",
            ),
            (
                PathFault::NoWorkspace(system()),
                "cannot resolve workspace root: open /w/real: permission denied",
            ),
        ] {
            let want = signal_and("ToolFailed", &format!("path rejected: {want}"));
            for (init, _) in TOOLS {
                let end = FileEnd::Rejected(fault.clone());
                assert_eq!(ended(&tool(init), &message(), end), want, "{init}");
            }
        }
    }

    #[test]
    fn a_write_tells_the_bytes_and_the_file() {
        for (content, count) in [("", 0), ("hé\r\n", 5)] {
            let message = json!({"path": "p", "content": content});
            let want = format!("wrote {count} bytes to real");
            let got = ended(&tool(WRITE), &message, written());
            assert_eq!(got, signal_and("ToolDone", &want));
        }
        let over = FileEnd::OverDirectory {
            file: b"real".into(),
        };
        let want = signal_and("CommandError", "!write snapshot p: real is a directory");
        assert_eq!(ended(&tool(WRITE), &message(), over), want);
    }

    #[test]
    fn an_edit_tells_why_it_changed_nothing() {
        let got = ended(&tool(EDIT), &message(), written());
        assert_eq!(got, signal_and("EditDone", "replacement applied in real"));
        let got = ended(&tool(EDIT), &message(), kept(2, "o o"));
        let want = "ambiguous match: 2 occurrences found in real";
        assert_eq!(got, signal_and("ToolFailed", want));

        let shown = |content: &str| {
            let (signal, output) = ended(&tool(EDIT), &message(), kept(0, content));
            assert_eq!(signal, "ToolFailed");
            let before = "search text not found in real\n\nCurrent file contents:\n";
            let shown = output.strip_prefix(before);
            shown.unwrap_or_else(|| panic!("{output}")).to_owned()
        };
        assert_eq!(shown("a\nb"), "1|a\n2|b");
        assert_eq!(shown(""), "1|");
        let (hundred, more) = (shown(&"l\n".repeat(99)), shown(&"l\n".repeat(101)));
        assert!(hundred.starts_with("  1|l\n  2|l\n"), "{hundred}");
        assert!(hundred.ends_with("\n 99|l\n100|"), "{hundred}");
        assert!(
            more.ends_with("\n 99|l\n100|l\n\n... 2 lines omitted"),
            "{more}"
        );
    }

    #[test]
    fn a_fault_of_the_system_is_told_to_a_model_by_a_read_alone() {
        let told = "open /w/real: permission denied";
        for (init, part, want) in [
            (READ, Part::Read, "cannot read p: "),
            (WRITE, Part::Read, "!write snapshot p: "),
            (WRITE, Part::MakeDirectory, "!write mkdir p: "),
            (WRITE, Part::Write, "!write p: "),
            (EDIT, Part::Read, "!edit read p: "),
            (EDIT, Part::Write, "!edit write p: "),
        ] {
            let end = FileEnd::Failed {
                part,
                fault: fault(),
            };
            let signal = if init == READ {
                "ToolFailed"
            } else {
                "CommandError"
            };
            let want = signal_and(signal, &format!("{want}{told}"));
            assert_eq!(ended(&tool(init), &message(), end), want, "{init} {part:?}");
        }
    }

    #[test]
    fn a_search_ends_as_its_exit_status_says() {
        let failed = |status: i32, output: &str| {
            let note =
                r"Note: query uses ripgrep regex syntax, not glob. Use \.go$ to match Go files.";
            format!("find failed (exit {status}): {output}\n{note}")
        };
        let held = |status| {
            FileEnd::Found(ExecEnd::Held {
                status,
                output: b"x\n".into(),
            })
        };
        let not_started = StartError::NotFound {
            program: "rg".to_owned(),
        };
        for (end, signal, want) in [
            (
                exited(0, "\n a:1:x \t\r\n\n"),
                "ToolDone",
                "\n a:1:x \t\r".to_owned(),
            ),
            (exited(0, ""), "ToolDone", String::new()),
            (exited(1, "x\n"), "ToolDone", String::new()),
            (exited(2, "x\ny\n\n"), "ToolFailed", failed(2, "x\ny")),
            (exited(3, ""), "ToolFailed", failed(3, "")),
            (held(1), "ToolDone", String::new()),
            (held(2), "ToolFailed", failed(2, "x")),
            (
                held(0),
                "ToolFailed",
                "find error: exec: WaitDelay expired before I/O complete".to_owned(),
            ),
            (
                FileEnd::Found(ExecEnd::Killed {
                    output: b"x".into(),
                }),
                "ToolFailed",
                "find error: <nil>".to_owned(),
            ),
            (
                FileEnd::Found(ExecEnd::NotStarted(not_started)),
                "ToolFailed",
                "find error: exec: \"rg\": executable file not found in $PATH".to_owned(),
            ),
        ] {
            let case = format!("{end:?}");
            let got = ended(&tool(FIND), &message(), end);
            assert_eq!(got, signal_and(signal, &want), "{case}");
        }
    }

    #[test]
    fn a_success_alone_is_cut_to_so_many_lines() {
        let lines = |count: usize| "l\n".repeat(count);
        for (cap, most) in [
            ("", 200),
            ("output_cap: null", 200),
            ("output_cap: 0", 200),
            ("output_cap: -3", 200),
            ("output_cap: 3", 3),
            ("output_cap: 1.5", 1),
        ] {
            let tool = configured(FIND, cap).expect("a tool");
            let found = |status, count| ended(&tool, &message(), exited(status, &lines(count))).1;
            let whole = lines(most);
            assert_eq!(found(0, most), whole.trim_end(), "{cap:?}");
            assert_eq!(
                found(0, most + 2),
                format!("{whole}\n... 2 lines omitted"),
                "{cap:?}"
            );
            assert!(!found(2, most + 2).contains("omitted"), "{cap:?}");
        }
    }

    #[test]
    fn a_cap_that_is_no_number_refuses_the_profile() {
        for cap in ["many", "'2'", "[1]", "true"] {
            for (init, _) in TOOLS {
                let tool = configured(init, &format!("output_cap: {cap}"));
                assert_eq!(tool, Err(FileConfigError::OutputCap), "{init} of {cap}");
            }
        }
    }

    #[test]
    fn a_time_limit_names_the_tool_whatever_it_is_declared_as() {
        for (init, name) in TOOLS {
            let want = format!("timeout: {name}!timeout executing {name} after 1m30s");
            let got = ended(&tool(init), &message(), FileEnd::TimedOut);
            assert_eq!(got, signal_and("CommandError", &want));
        }
    }

    #[test]
    fn the_end_of_another_tools_work_is_none_of_this_one() {
        let refused = |part| FileEnd::Failed {
            part,
            fault: fault(),
        };
        let found = || exited(0, "");
        for (init, ends) in [
            (
                READ,
                vec![written(), kept(0, ""), found(), refused(Part::Write)],
            ),
            (WRITE, vec![read(""), kept(0, ""), found()]),
            (EDIT, vec![read(""), found(), refused(Part::MakeDirectory)]),
            (
                FIND,
                vec![
                    read(""),
                    written(),
                    refused(Part::Read),
                    FileEnd::Found(ExecEnd::TimedOut),
                ],
            ),
        ] {
            for end in ends {
                let case = format!("{init} {end:?}");
                let decided = tool(init).decide(&log(&message()), end, LIMIT);
                assert_eq!(decided, None, "{case}");
            }
        }
    }

    #[test]
    fn an_edit_replaces_bytes_that_are_there_once() {
        let edit = |content: &[u8], old: &str, new: &str| {
            let (old, new) = (old.to_owned(), new.to_owned());
            Edit { old, new }.apply(content)
        };
        for (content, old, new, want) in [
            (
                &b"foo bar\nfoo"[..],
                "foo bar",
                "$1 \\1 &",
                Ok(&b"$1 \\1 &\nfoo"[..]),
            ),
            (b"foo bar\nfoo", "foo", "x", Err(2)),
            (b"foo", "Foo", "x", Err(0)),
            (b"", "x", "y", Err(0)),
            (b"ab", "b", "b", Ok(b"ab")),
            // Two that overlap are one, and the first one is it.
            (b"aaa", "aa", "b", Ok(b"ba")),
            (b"aaaa", "aa", "b", Err(2)),
            (b"a\r\nb", "a\nb", "x", Err(0)),
            (b"\0\xffx\xfe", "x", "\u{e9}", Ok(b"\0\xff\xc3\xa9\xfe")),
        ] {
            let got = edit(content, old, new);
            assert_eq!(got, want.map(Vec::from), "{old} in {content:?}");
        }
    }
}

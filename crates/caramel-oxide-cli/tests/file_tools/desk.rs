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

//! The files of a case in a directory of their own, and a program that is run
//! there: caramel-oxide, or agent-kernel, which has the same command line.

use std::collections::BTreeMap;
use std::env;
use std::fs::{self, Permissions};
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Map, Value, json};
use tempfile::TempDir;

use super::cases::{self, Case, Search};

const CORE_ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../.sdlc-workflows/agent-core"
);

/// The workspace, and beside it what is no part of a case: the profile and the
/// request, and the directory of the script in `rg`'s place.
const WORK: &str = "work";
const PROFILE: &str = "profile";
const SEARCH: &str = "search";

/// What begins the line of standard error that names the last state, which has
/// the step's signal in its name.
const ENDED: &str = "final machine state: Ended";

/// Starts a program that makes files with the modes of the cases.
const WITH_UMASK: &str = r#"umask 022; exec "$@""#;

/// What the script in `rg`'s place does first.
const SCRIPT: &str = "#!/bin/sh\ncd \"${0%/*}\"\nprintf '%s\\0' \"$@\" > args\n\
                      /bin/cat stdout; /bin/cat stderr >&2\n";

pub struct Desk {
    _directory: TempDir,
    top: PathBuf,
    before: BTreeMap<String, Entry>,
}

/// What is at a path, with no link followed.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Entry {
    Link(PathBuf),
    Directory {
        mode: u32,
    },
    File {
        mode: u32,
        number: u64,
        content: Vec<u8>,
    },
}

impl Desk {
    /// Lays down the files of a case.
    pub fn new(case: &Case) -> Self {
        let directory = TempDir::new().expect("a temporary directory");
        let top = directory.path().canonicalize().expect("it is there");
        let mut desk = Self {
            _directory: directory,
            top,
            before: BTreeMap::new(),
        };
        let work = desk.top.join(WORK);
        fs::create_dir(&work).expect("a workspace");
        let mut modes = BTreeMap::new();
        for (path, file) in case.files() {
            let path = work.join(path);
            let above = path.parent().expect("it is in the directory");
            fs::create_dir_all(above).expect("a directory");
            let usual = if let Some(target) = file["symlink"].as_str() {
                symlink(desk.filled(target), path).expect("a link");
                continue;
            } else if file["dir"] == true {
                fs::create_dir_all(&path).expect("a directory");
                0o755
            } else {
                fs::write(&path, cases::bytes(file)).expect("a file");
                0o644
            };
            let mode = file["mode"].as_str();
            let mode = mode.map(|mode| u32::from_str_radix(mode, 8).expect("a mode"));
            modes.insert(path, mode.unwrap_or(usual));
        }
        // What is in a directory comes before it, whose mode may shut it.
        for (path, mode) in modes.iter().rev() {
            set_mode(path, *mode);
        }
        desk.before = desk.look();
        desk
    }

    /// Runs `program` with the call of the case, and returns what it did, by the
    /// fields of a case.
    pub fn run(&self, program: &Path, case: &Case) -> Value {
        for (name, text) in profile(case.tool()) {
            self.write(PROFILE, name, &text.to_string());
        }
        let request = self.filled(&case.parameters().to_string());
        self.write(PROFILE, "request.json", &request);
        let work = self.top.join(WORK);
        let directory = match case.directory() {
            None => work.clone(),
            Some(beside) => match beside.strip_prefix("../") {
                Some(name) => self.top.join(name),
                None => beside.into(),
            },
        };
        let mut command = Command::new("/bin/sh");
        command
            .args(["-c", WITH_UMASK, "sh"])
            .arg(program)
            .arg("--profile")
            .arg(self.top.join(PROFILE).join("profile.yaml"))
            .arg("--request")
            .arg(self.top.join(PROFILE).join("request.json"))
            .args(["--core-root", CORE_ROOT, "--directory"])
            .arg(directory)
            .current_dir(work)
            // A launcher that has agent-kernel's name then starts agent-kernel.
            .env("AGENT_KERNEL_ENGINE", "agent-kernel")
            .env_remove("RIPGREP_CONFIG_PATH")
            .stdin(Stdio::null());
        match case.search() {
            Search::None | Search::Ripgrep => {}
            Search::Missing => {
                command.env("PATH", self.top.join(PROFILE));
            }
            Search::Script(script) => {
                self.install(script);
                command.env("PATH", self.top.join(SEARCH));
            }
        }
        self.did(case, &command.output().expect("the program starts"))
    }

    fn did(&self, case: &Case, output: &Output) -> Value {
        let errors = String::from_utf8_lossy(&output.stderr);
        let after_prefix = |prefix: &str| errors.lines().find_map(|line| line.strip_prefix(prefix));
        let signal = after_prefix(ENDED);
        let signal = signal.unwrap_or_else(|| panic!("{}: {errors}", case.name));
        let written = output.stdout.strip_suffix(b"\n").unwrap_or_default();
        let error = after_prefix(&format!("{} failed: ", case.tool()));
        let error = error.filter(|_| written.is_empty());
        let (after, modes) = self.changes();
        cases::did(|field| {
            Some(match field {
                "signal" => signal.into(),
                "output" => cases::value(&self.emptied(written)),
                "error" => cases::value(&self.emptied(error?.as_bytes())),
                "after" => some(&after)?,
                "after_modes" => some(&modes)?,
                "rg_args" => self.searched()?.into(),
                other => panic!("no field {other}"),
            })
        })
    }

    /// Returns each file that was added or changed, and the mode of each of those
    /// and of each directory that was made.
    fn changes(&self) -> (Map<String, Value>, Map<String, Value>) {
        let after = self.look();
        let (mut files, mut modes) = (Map::new(), Map::new());
        for (path, entry) in &after {
            let before = self.before.get(path);
            if before == Some(entry) {
                continue;
            }
            let mode = match entry {
                Entry::Link(target) => panic!("{path} leads to {}", target.display()),
                Entry::Directory { mode } => mode,
                Entry::File {
                    mode,
                    number,
                    content,
                } => {
                    if let Some(Entry::File { number: old, .. }) = before {
                        assert_eq!(number, old, "another file is in the place of {path}");
                    }
                    files.insert(path.clone(), cases::value(content));
                    mode
                }
            };
            modes.insert(path.clone(), format!("{mode:04o}").into());
        }
        let gone = self.before.keys().find(|path| !after.contains_key(*path));
        assert_eq!(gone, None, "nothing is taken away");
        (files, modes)
    }

    /// Puts a script in the place of `rg`.
    fn install(&self, script: &Value) {
        for stream in ["stdout", "stderr"] {
            let text = script[stream].as_str().unwrap_or_default();
            self.write(SEARCH, stream, text);
        }
        let end = match script["signal"].as_u64() {
            Some(signal) => format!("kill -{signal} $$\n"),
            None => format!("exit {}\n", script["exit"]),
        };
        self.write(SEARCH, "text", &format!("{SCRIPT}{end}"));
        // A process of its own writes it: a file that is open for writing here
        // could be held by a process of another case, and would not run then.
        let mut sh = Command::new("/bin/sh");
        let sh = sh.args(["-c", "cat text > rg && chmod 755 rg"]);
        let status = sh.current_dir(self.top.join(SEARCH)).status();
        assert!(status.expect("sh runs").success());
    }

    /// Returns the arguments that the script in `rg`'s place was given.
    fn searched(&self) -> Option<Vec<Value>> {
        let given = fs::read(self.top.join(SEARCH).join("args")).ok()?;
        let given = given.strip_suffix(b"\0")?.split(|byte| *byte == 0);
        Some(given.map(|one| cases::value(&self.emptied(one))).collect())
    }

    fn write(&self, below: &str, name: &str, text: &str) {
        let directory = self.top.join(below);
        fs::create_dir_all(&directory).expect("a directory");
        fs::write(directory.join(name), text).expect("a file");
    }

    /// Returns a text of a case with the paths of this desk in it.
    fn filled(&self, text: &str) -> String {
        let work = self.top.join(WORK);
        text.replace("{workspace}", work.to_str().expect("a path in UTF-8"))
    }

    /// Returns bytes with the paths of this desk taken out.
    fn emptied(&self, bytes: &[u8]) -> Vec<u8> {
        let top = self.top.to_str().expect("a path in UTF-8");
        let work = replaced(bytes, &format!("{top}/{WORK}"), "{workspace}");
        replaced(&work, top, "{top}")
    }

    /// Returns what is in the directory, by its path from the workspace, without
    /// what is no part of the case.
    fn look(&self) -> BTreeMap<String, Entry> {
        let mut all = BTreeMap::new();
        let names = fs::read_dir(&self.top).expect("a directory");
        for name in names.map(|entry| entry.expect("an entry").file_name()) {
            let name = name.to_str().expect("a name in UTF-8");
            match name {
                PROFILE | SEARCH => {}
                WORK => inside(&self.top.join(WORK), "", &mut all),
                beside => one(&self.top.join(name), format!("../{beside}"), &mut all),
            }
        }
        all
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        // The temporary directory goes next, with what nobody may open.
        open(&self.top);
    }
}

/// Returns an object, or `None` when it is empty.
fn some(fields: &Map<String, Value>) -> Option<Value> {
    (!fields.is_empty()).then(|| fields.clone().into())
}

/// Adds what is at `path`, and all that is in it.
fn one(path: &Path, name: String, all: &mut BTreeMap<String, Entry>) {
    let there = path.symlink_metadata().expect("an entry");
    let mode = there.mode() & 0o7777;
    let entry = if there.is_symlink() {
        Entry::Link(path.read_link().expect("a link"))
    } else if there.is_dir() {
        set_mode(path, mode | 0o700);
        inside(path, &format!("{name}/"), all);
        set_mode(path, mode);
        Entry::Directory { mode }
    } else {
        set_mode(path, mode | 0o400);
        let content = fs::read(path).expect("a file");
        set_mode(path, mode);
        Entry::File {
            mode,
            number: there.ino(),
            content,
        }
    };
    all.insert(name, entry);
}

fn inside(directory: &Path, before: &str, all: &mut BTreeMap<String, Entry>) {
    for entry in fs::read_dir(directory).expect("a directory") {
        let entry = entry.expect("an entry");
        let name = entry.file_name().into_string().expect("a name in UTF-8");
        one(&entry.path(), format!("{before}{name}"), all);
    }
}

/// Gives each directory below a mode in which it can be removed.
fn open(directory: &Path) {
    for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            set_mode(&entry.path(), 0o755);
            open(&entry.path());
        }
    }
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, Permissions::from_mode(mode)).expect("a mode");
}

/// Returns `bytes` with each `from` replaced.
fn replaced(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
    let (mut out, mut rest) = (Vec::new(), bytes);
    while let Some((first, after)) = rest.split_first() {
        if let Some(after) = rest.strip_prefix(from.as_bytes()) {
            out.extend_from_slice(to.as_bytes());
            rest = after;
        } else {
            out.push(*first);
            rest = after;
        }
    }
    out
}

/// Returns the files of a profile whose machine runs `tool` once on the request,
/// prints the step's output, and ends in a state with the name of its signal.
fn profile(tool: &str) -> [(&'static str, Value); 3] {
    let done = if tool == "edit" {
        "EditDone"
    } else {
        "ToolDone"
    };
    let signals = [done, "ToolFailed", "CommandError"];
    let ended = signals.map(|signal| format!("Ended{signal}"));
    let mut states = vec![json!({"name": "Start"}), json!({"name": "Called"})];
    let mut all_signals = vec![json!({"name": "Seed"})];
    let mut transitions = vec![json!({
        "state": "Start", "signal": "Seed", "next": "Called", "action": tool, "summary": true,
    })];
    for (signal, ended) in signals.iter().zip(&ended) {
        states.push(json!({"name": ended, "run_status": "succeeded"}));
        all_signals.push(json!({"name": signal}));
        transitions.push(json!({"state": "Called", "signal": signal, "next": ended}));
    }
    let profile = json!({
        "kind": "agent-profile", "schema_version": 1, "name": "probe",
        "packages": ["agent-core-tools"], "machine": "machine.yaml",
        "tools": ["selection.yaml"],
        "tool_declarations": [format!("agent-core-tools:builtin/{tool}.yaml")],
    });
    let selection = json!({"kind": "tool-selection", "schema_version": 1, "tools": [tool]});
    let machine = json!({
        "kind": "machine", "schema_version": 1, "name": "probe",
        "purpose": "Calls one tool.", "external_labels": ["seed"],
        "initial_state": "Start", "terminal_states": ended,
        "budget": {"command_timeout": "5m", "max_iterations": 9},
        "states": states, "signals": all_signals, "transitions": transitions,
    });
    [
        ("profile.yaml", profile),
        ("selection.yaml", selection),
        ("machine.yaml", machine),
    ]
}

/// Returns where the program `name` is on the `PATH`, which a case may replace.
pub fn on_path(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    env::split_paths(&path)
        .map(|directory| directory.join(name))
        .find(|file| file.is_file())
}

/// Whether the tests run as the superuser, who may read what nobody may.
pub fn is_root() -> bool {
    let directory = TempDir::new().expect("a temporary directory");
    let file = directory.path().join("shut");
    fs::write(&file, "").expect("a file");
    set_mode(&file, 0);
    fs::read(file).is_ok()
}

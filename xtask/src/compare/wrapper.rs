// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The program named `agent-kernel` that the suite finds first on the `PATH`.
//!
//! It is this binary under another name ([`is_called`]). It starts the engine
//! under test with the arguments and the environment it got, and passes standard
//! input, both outputs, the exit status, and signals through. The suite starts
//! it, and so do the engine (`--child-agent-binary`) and the shell scripts of the
//! words, so each child run leaves a record of its own.
//!
//! Where its files go must not depend on the environment, because the suite
//! starts some runs with one it made itself. Each test of the suite has its own
//! file of the wrapper, and the directory above the file's holds the name of the
//! engine and the records ([`Station`]).
//!
//! For a run that asks a model it starts a [`relay`](super::relay), points the
//! run's [`binding`](super::binding) there, and keeps what the engine sends.
//!
//! Both outputs can be one pipe, and then their order can matter to the caller.
//! An engine writes its report after everything but the last two lines of
//! standard error, so the wrapper keeps the report and those two lines until
//! both outputs have ended and then writes them in that order.

use std::env;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::thread;

use anyhow::{Context, Result};
use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM, SIGUSR1, SIGUSR2};
use signal_hook::iterator::Signals;

use super::binding::{Binding, Repointed};
use super::engine::Engine;
use super::record::{Exit, Recording, Started, is_last_line};
use super::relay::Relay;

/// The name the suite and the words know the engine by.
pub const NAME: &str = "agent-kernel";

/// The exit status of a wrapper that could not do its work. No engine uses it.
const BROKEN: u8 = 125;

/// The signals a program can act on, which go to the engine.
const PASSED_ON: [i32; 6] = [SIGHUP, SIGINT, SIGQUIT, SIGTERM, SIGUSR1, SIGUSR2];

const KILL: &str = "/bin/kill";

/// Ends the engine, by its process id, when the wrapper is gone without a word: a
/// wrapper that is killed cannot pass that signal on. It puts the run's binding back
/// then, too, when there is one: the first path to the second.
const WATCH: [&str; 2] = [
    "-c",
    "read -r over || { kill -9 \"$0\"; [ -z \"$1\" ] || mv -f \"$1\" \"$2\"; } 2> /dev/null",
];

/// The directory that belongs to one test of the suite on one engine.
pub struct Station {
    root: PathBuf,
}

impl Station {
    const BIN: &str = "bin";
    pub const RUNS: &str = "runs";
    const ENGINE: &str = "engine.json";
    const ASIDE: &str = "aside";

    /// Lays the directory down, with `wrapper` in it.
    ///
    /// # Errors
    ///
    /// Returns an error when a file cannot be written.
    pub fn lay_down(root: &Path, wrapper: &Path, engine: &Engine) -> Result<Self> {
        let station = Self {
            root: root.to_owned(),
        };
        fs::create_dir_all(station.bin())?;
        fs::create_dir_all(station.runs())?;
        fs::write(root.join(Self::ENGINE), serde_json::to_vec(engine)?)?;
        give_its_own(wrapper, &station.bin().join(NAME))
            .with_context(|| format!("placing {}", wrapper.display()))?;
        Ok(station)
    }

    /// The station of the running wrapper.
    fn of_this_program() -> Result<Self> {
        // The suite links to the program from other directories.
        let program = env::current_exe()?.canonicalize()?;
        let root = program
            .parent()
            .and_then(Path::parent)
            .context("the wrapper is in no directory of a test")?;
        Ok(Self {
            root: root.to_owned(),
        })
    }

    /// The directory that goes first on the `PATH`.
    pub fn bin(&self) -> PathBuf {
        self.root.join(Self::BIN)
    }

    /// Where a binding is while a run has a relay in its place.
    pub fn aside(&self) -> PathBuf {
        self.root.join(Self::ASIDE)
    }

    /// The directory of the records.
    pub fn runs(&self) -> PathBuf {
        self.root.join(Self::RUNS)
    }

    fn engine(&self) -> Result<Engine> {
        let path = self.root.join(Self::ENGINE);
        let written = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        Ok(serde_json::from_slice(&written)?)
    }
}

/// Puts `wrapper` at `place`.
///
/// macOS now and then ends a program with SIGKILL as it starts, when another
/// process makes or removes a link to the same file at that moment: 4 of 824 runs
/// of tests/compare.rs, and none of 1300 with a file for each. There a copy
/// shares its blocks. On Linux a file that was just written can be busy, and a link
/// cannot.
fn give_its_own(wrapper: &Path, place: &Path) -> io::Result<()> {
    if cfg!(target_os = "macos") {
        fs::copy(wrapper, place).map(drop)
    } else {
        fs::hard_link(wrapper, place)
    }
}

/// Whether this process was started as the wrapper.
pub fn is_called() -> bool {
    env::args_os()
        .next()
        .is_some_and(|program| Path::new(&program).file_name() == Some(NAME.as_ref()))
}

/// Runs the engine once and records it.
pub fn main() -> ExitCode {
    match wrap() {
        Ok(Exit::Status(status)) => std::process::exit(status),
        Ok(Exit::Signal(signal)) => {
            // Ends this process as the engine ended. It returns only for a
            // signal that does not end a process, and no such signal did.
            let _ = signal_hook::low_level::emulate_default_handler(signal);
            std::process::exit(128 + signal)
        }
        Err(error) => {
            eprintln!("cargo xtask compare, the wrapper of {NAME}: {error:#}");
            ExitCode::from(BROKEN)
        }
    }
}

fn wrap() -> Result<Exit> {
    let station = Station::of_this_program()?;
    let engine = station.engine()?;
    let started = started()?;
    let recording = Recording::begin(&station.runs(), &started, &engine)?;
    // Taken before the engine starts, so that no signal is lost between, and before
    // the binding names a relay, so that none ends this process then.
    let mut signals = Signals::new(PASSED_ON)?;
    let listening = Listening::begin(&station, &started, &recording)?;

    let mut command = Command::new(&engine.program);
    command
        .arg0(NAME)
        .args(env::args_os().skip(1))
        .args(engine.model_flag(&started))
        .args(engine.child_flags(&started, &station.bin().join(NAME)))
        .args(engine.transition_flags(&recording.transitions()))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .with_context(|| format!("starting {}", engine.program.display()))?;
    let pid = child.id().to_string();
    let mut watch = Command::new("/bin/sh")
        .args(WATCH)
        .arg(&pid)
        .args(listening.iter().flat_map(Listening::paths))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("starting the watch over the engine")?;
    thread::spawn(move || {
        for signal in signals.forever() {
            // The engine can have ended already, and then there is nothing to do.
            let _ = Command::new(KILL)
                .args([format!("-{signal}"), pid.clone()])
                .stderr(Stdio::null())
                .status();
        }
    });

    pass_through(&mut child, &engine, &recording)?;
    let status = child.wait()?;
    if let Some(listening) = listening {
        listening.end()?;
    }
    if let Some(mut over) = watch.stdin.take() {
        // The watch ends with this line, and it has ended already if this fails.
        let _ = over.write_all(b"\n");
    }
    let exit = match (status.code(), status.signal()) {
        (Some(code), _) => Exit::Status(code),
        (None, signal) => Exit::Signal(signal.context("the engine ended without a status")?),
    };
    recording.end(exit)?;
    Ok(exit)
}

/// What keeps the requests of a run to its model.
pub struct Listening {
    relay: Relay,
    /// The binding is put back when this goes, so also when the wrapper ends with an
    /// error.
    binding: Repointed,
}

impl Listening {
    /// Begins to listen, where the run asks a model. Where its requests cannot be
    /// kept the record says why, and the run goes on without.
    ///
    /// # Errors
    ///
    /// Returns an error when the record cannot be written.
    pub fn begin(
        station: &Station,
        started: &Started,
        recording: &Recording,
    ) -> Result<Option<Self>> {
        let binding = match Binding::of(started, &station.root) {
            Ok(Some(binding)) => binding,
            Ok(None) => return Ok(None),
            Err(why) => {
                recording.not_kept(&why)?;
                return Ok(None);
            }
        };
        // Where nobody answers the engine has to find that out itself, and it sends
        // nothing.
        let Some(relay) = Relay::start(binding.provider(), recording.sent())? else {
            return Ok(None);
        };
        match binding.point_at(relay.address(), &station.aside()) {
            Ok(binding) => Ok(Some(Self { relay, binding })),
            Err(error) => {
                recording.not_kept(&format!("its binding cannot name a relay: {error}"))?;
                relay.finish()?;
                Ok(None)
            }
        }
    }

    /// Where the binding is, and where it belongs.
    fn paths(&self) -> [&Path; 2] {
        [&self.binding.original, &self.binding.file]
    }

    /// Ends when the engine has ended.
    ///
    /// # Errors
    ///
    /// Returns an error when a request could not be kept.
    pub fn end(self) -> Result<()> {
        drop(self.binding);
        self.relay.finish()
    }
}

/// What this process was started with.
fn started() -> Result<Started> {
    let mut started = Started {
        arguments: env::args_os()
            .skip(1)
            .map(|argument| argument.to_string_lossy().into_owned())
            .collect(),
        directory: env::current_dir()?.to_string_lossy().into_owned(),
        request: None,
    };
    // A request that cannot be read is the engine's to refuse.
    started.request = started
        .value("--request")
        .and_then(|path| fs::read(path).ok())
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    Ok(started)
}

/// Passes both outputs of the engine to this process's own, and keeps them.
fn pass_through(child: &mut Child, engine: &Engine, recording: &Recording) -> Result<()> {
    let mut stdout = child.stdout.take().context("the engine has no output")?;
    let stderr = child.stderr.take().context("the engine has no errors")?;
    let mut report_file = File::create(recording.report())?;
    let mut diagnostics_file = File::create(recording.diagnostics())?;

    let reading = thread::spawn(move || -> io::Result<Vec<u8>> {
        let mut report = Vec::new();
        let mut chunk = [0; 8192];
        loop {
            let length = stdout.read(&mut chunk)?;
            if length == 0 {
                return Ok(report);
            }
            report_file.write_all(&chunk[..length])?;
            report.extend_from_slice(&chunk[..length]);
        }
    });

    // Writing to the caller can fail when it has closed its end. The run goes on
    // and is recorded all the same, as it would without the wrapper.
    let mut last_lines = Vec::new();
    let mut lines = BufReader::new(stderr);
    let mut line = Vec::new();
    while lines.read_until(b'\n', &mut line)? > 0 {
        let text = String::from_utf8_lossy(&line);
        if !engine.is_notice_of_the_flags(&text) {
            diagnostics_file.write_all(&line)?;
            if is_last_line(&text) {
                last_lines.extend_from_slice(&line);
            } else {
                let mut stderr = io::stderr();
                let _ = stderr.write_all(&last_lines);
                let _ = stderr.write_all(&line);
                last_lines.clear();
            }
        }
        line.clear();
    }
    let report = reading
        .join()
        .map_err(|_| anyhow::anyhow!("reading the engine's output failed"))??;
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(&report);
    let _ = stdout.flush();
    let _ = io::stderr().write_all(&last_lines);
    Ok(())
}

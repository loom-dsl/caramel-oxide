// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! A prefix, some repositories, and a directory outside any, for one test.

use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output};
use std::thread;
use std::time::{Duration, Instant};

use canary::log::{Chooser, Exit, Start, read};
use canary::{CaramelOxide, Engine, GoEngine, Prefix, State};
use tempfile::TempDir;

const HANGS_AFTER: Duration = Duration::from_mins(1);

pub const TPM: &str = "https://github.com/mesh-intelligence/tpm.git";
pub const ANOTHER: &str = "https://github.com/mesh-intelligence/tpm-reports.git";

/// Says which engine it is, whatever it is started with.
pub const SAYS_ITS_NAME: &str = "echo \"${0##*/}\"";

/// What a line begins with that the program itself says.
pub const CANARY: &str = "the canary of caramel-oxide: ";

pub struct Home {
    /// It lies in the system's directory for temporary files, because the target
    /// directory lies in a repository.
    dir: TempDir,
    pub prefix: Prefix,
}

impl Home {
    /// A home in which both engines are `script`.
    pub fn new(script: &str) -> Self {
        let dir = tempfile::tempdir().expect("a directory");
        let root = dir.path().canonicalize().expect("it is there");
        let prefix = Prefix::new(root.join("prefix"));
        let home = Self { dir, prefix };
        fs::create_dir_all(home.prefix.share()).expect("make share");
        fs::create_dir_all(home.prefix.program().with_file_name("")).expect("make bin");
        // A copy, because macOS now and then kills a program that starts while
        // another process links to its file (xtask/src/compare/wrapper.rs).
        fs::copy(env!("CARGO_BIN_EXE_canary"), home.prefix.program()).expect("copy the program");
        for engine in Engine::ALL {
            home.write_engine(engine, script);
        }
        let state = State {
            on: true,
            agent_kernel: GoEngine {
                version: version(Engine::AgentKernel),
            },
            caramel_oxide: CaramelOxide {
                version: version(Engine::CaramelOxide),
                commit: "2d12b90".to_owned(),
            },
        };
        state.write(&home.prefix.state()).expect("write the state");
        home
    }

    pub fn write_engine(&self, engine: Engine, script: &str) {
        let program = self.prefix.engine(engine);
        fs::write(&program, format!("#!/bin/sh\n{script}\n")).expect("write the engine");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("chmod");
    }

    /// The path of `name`, with no link in it.
    pub fn path(&self, name: &str) -> PathBuf {
        self.dir
            .path()
            .canonicalize()
            .expect("it is there")
            .join(name)
    }

    /// Makes a directory.
    pub fn directory(&self, name: &str) -> PathBuf {
        let path = self.path(name);
        fs::create_dir_all(&path).expect("make a directory");
        path
    }

    /// Makes a repository with the remote `origin` and one commit.
    pub fn repository(&self, name: &str, origin: &str) -> PathBuf {
        let path = self.directory(name);
        git(&path, ["init", "--quiet"]);
        git(&path, ["remote", "add", "origin", origin]);
        git(&path, ["commit", "--quiet", "--allow-empty", "-m", "one"]);
        path
    }

    /// Starts `program` as a skill does, by the name alone.
    pub fn command(&self, directory: &Path) -> Command {
        let mut command = Command::new(self.prefix.program());
        self.prepare(&mut command, directory);
        command
    }

    /// Gives `command` the test's own environment and nothing of the caller's.
    pub fn prepare(&self, command: &mut Command, directory: &Path) {
        let bin = self.prefix.program().with_file_name("");
        command
            .env_clear()
            .env("HOME", "/nonexistent")
            .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
            .current_dir(directory);
    }

    /// The only start in the log.
    pub fn only_start(&self) -> Start {
        let mut starts = self.starts();
        assert_eq!(starts.len(), 1, "{starts:?}");
        starts.remove(0)
    }

    pub fn starts(&self) -> Vec<Start> {
        let log = read(&self.prefix.log()).expect("read the log");
        assert_eq!(log.unreadable, 0);
        log.starts
    }

    /// Waits until a script has written the line, and returns it.
    pub fn wait_for(&self, name: &str) -> String {
        let written = until(&format!("{name} is written"), || {
            let text = fs::read_to_string(self.path(name)).ok();
            text.filter(|text| text.ends_with('\n'))
        });
        written.trim().to_owned()
    }
}

/// The version that the state has of an engine.
pub fn version(engine: Engine) -> String {
    format!("{engine} version 1")
}

/// What the log says of a start, but for the times.
pub fn facts(start: &Start) -> (Engine, Chooser, Exit) {
    let begun = &start.begun;
    assert_eq!(begun.version, Some(version(begun.engine)));
    (begun.engine, begun.chosen_by, start.exit)
}

pub fn git<S: AsRef<OsStr>>(directory: &Path, arguments: impl IntoIterator<Item = S>) {
    let status = Command::new("git")
        .args(["-c", "user.name=test", "-c", "user.email=test@localhost"])
        .args(arguments)
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/usr/local/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("HOME", "/nonexistent")
        .current_dir(directory)
        .status()
        .expect("git runs");
    assert!(status.success(), "git in {}", directory.display());
}

pub fn run(command: &mut Command) -> Output {
    command.output().expect("the program runs")
}

pub fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("a text")
}

pub fn until<T>(what: &str, mut holds: impl FnMut() -> Option<T>) -> T {
    let started = Instant::now();
    loop {
        if let Some(value) = holds() {
            return value;
        }
        assert!(started.elapsed() < HANGS_AFTER, "waited for: {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

pub fn ended(mut child: Child) -> ExitStatus {
    until("the program ends", || child.try_wait().expect("wait"))
}

/// Sends `signal` to `process`, and returns whether that is there.
pub fn send(signal: &str, process: &str) -> bool {
    let mut kill = Command::new("/bin/kill");
    kill.args([&format!("-{signal}"), "--", process]);
    run(&mut kill).status.success()
}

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

//! sprint-weaver's suite: how it is laid down, what its tests are, and how one of
//! them runs.
//!
//! The suite has two parts, both in magefiles/: Go tests, and integration targets
//! of mage. Both run words on the `agent-kernel` that is first on the `PATH`, over
//! the home that `SPRINT_WEAVER_INSTALLED` names (its magefiles/kernel.go).
//!
//! Each test runs in a clone of its own, at the tag the home was installed from.
//! The checkout may stand at another commit, and the words keep what they read of
//! a corpus in the repository's .git, so in one clone for both engines the second
//! would find what the first had read and run fewer words.
//!
//! The Go tests skip every run of a word when no checkout of the Go engine lies
//! beside the suite, also in the installed mode, which never builds it. So each
//! clone has the directory beside it that they look for ([`lay_beside`]).

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, File};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};

use super::engine::Engine;
use super::fence::Fence;
use super::words;
use super::wrapper::{self, Station};

/// The variables that put the suite into its installed mode: the one of sprint-weaver,
/// and the one of the releases before the rename of 2026-12-05, which a suite of such a
/// release reads.
const INSTALLED: [&str; 2] = ["SPRINT_WEAVER_INSTALLED", "SDLC_MANAGER_INSTALLED"];

/// The file of a home that names the release in it, which is a tag of
/// sprint-weaver (sdlc-manager before 2026-12-05).
const RELEASE_FILE: &str = "release";

/// Where a clone of the suite lies, in the directory it belongs to.
const SOURCE: &str = "src/sdlc-manager";

const MAGEFILES: &str = "magefiles";
const MAGE: &str = "github.com/magefile/mage";

/// The engine's library in a home, which every word is run with.
const LIBRARY: &str = "agent-core";

/// The directory beside the suite that its tests look for, and what they look for
/// in it.
const GO_ENGINE: &str = "declarative-agents/agent-core";
const GO_ENGINE_COMMAND: &str = "cmd/agent-kernel";

/// The declarations in the engine's library, which a home holds too.
const LIBRARY_TOOLS: &str = "tools";

/// The prefix of the targets that test.
const INTEGRATION: &str = "integration:";

/// Integration targets that are no test of their own.
const NO_TESTS: [(&str, &str); 6] = [
    ("integration:all", "runs the other targets"),
    ("integration:github", "runs the other targets"),
    ("integration:githubUnit", "takes a repository on GitHub"),
    ("integration:image", "builds a container image"),
    (
        "integration:siteGolden",
        "writes the suite's own golden file",
    ),
    ("integration:siteKeep", "keeps a site for a reader"),
];

const NO_GITHUB: &str =
    "needs the real GitHub, and the comparison has no credential and no network";
const NO_GO_ENGINE: &str = "needs the Go engine's source in a declarative-agents checkout beside the suite, to convert a \
     corpus or to audit one that cites it";

/// What a test says that cannot run to its end for want of something that is not
/// here, and what that is. Such a test is no failure of an engine.
const NOT_HERE: [(&str, &str); 5] = [
    ("gh auth login", NO_GITHUB),
    ("declarative-agents checkout beside this", NO_GO_ENGINE),
    (
        "no checkout of github.com/mesh-intelligence/declarative-agents",
        NO_GO_ENGINE,
    ),
    (
        "cache for github.com/mesh-intelligence/declarative-agents is missing",
        NO_GO_ENGINE,
    ),
    ("convert the fixture: 0 documents", NO_GO_ENGINE),
];

/// Variables a test keeps from this process: none can hold a credential.
const KEPT: [&str; 5] = ["USER", "LOGNAME", "LANG", "LC_ALL", "TZ"];

/// How long one test may take before it counts as hanging. The longest takes
/// under a minute on an idle machine.
const HANGS_AFTER: Duration = Duration::from_mins(30);

/// How long a test that hangs has to end its words after it was told to.
const ENDS_WITHIN: Duration = Duration::from_secs(10);

const KILL: &str = "/bin/kill";

/// One test of the suite.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Test {
    pub name: String,
    part: Part,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    GoTest,
    Target,
}

impl Test {
    /// How the test's function begins in the source. Mage writes the first letter
    /// of a target small.
    fn declaration(&self) -> String {
        match self.part {
            Part::GoTest => format!("func {}(t *testing.T)", self.name),
            Part::Target => {
                let target = self.name.trim_start_matches(INTEGRATION);
                let (first, rest) = target.split_at(target.len().min(1));
                format!("func (Integration) {}{rest}(", first.to_uppercase())
            }
        }
    }
}

/// The directory of the records that a test left in its own.
pub fn records(directory: &Path) -> PathBuf {
    directory.join(Station::RUNS)
}

/// How a test ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    Failed(String),
    /// The suite did not run it, or could not, and says why.
    NotRun(String),
}

/// The suite, laid down and built.
pub struct Suite {
    fence: Fence,
    /// The clone it was built in, from which each test gets its own.
    source: PathBuf,
    /// A home directory with nothing in it.
    nobody: PathBuf,
    /// The program of the Go tests, and that of the targets.
    go_tests: PathBuf,
    targets: PathBuf,
    /// The program every test gets as a file of its own ([`wrapper`]).
    wrapper: PathBuf,
    environment: BTreeMap<OsString, OsString>,
    path: OsString,
    /// The copy of the home that every test reads.
    home: PathBuf,
    pub release: String,
    /// The names of the release's words, in order.
    pub words: Vec<String>,
    pub tests: Vec<Test>,
    /// The suite's source files, each with the tests it holds.
    files: Vec<(String, Vec<String>)>,
}

impl Suite {
    /// Lays the suite down under `work`, builds it, and lists its tests.
    ///
    /// # Errors
    ///
    /// Returns an error when the home or the checkout is not what it should be,
    /// and when the suite does not build from the modules Go has here.
    pub fn lay_down(work: &Path, checkout: &Path, home: &Path, fence: Fence) -> Result<Self> {
        let release = fs::read_to_string(home.join(RELEASE_FILE))
            .with_context(|| format!("{} holds no installed release", home.display()))?
            .trim()
            .to_owned();
        // Words vendor from the home, so the suite gets a copy it may break.
        let copied_home = work.join("home");
        copy_tree(home, &copied_home)?;
        let source = work.join(SOURCE);
        clone(checkout, "--local", &release, &source)?;

        let nobody = work.join("nobody");
        fs::create_dir_all(&nobody)?;
        let wrapper = work.join(wrapper::NAME);
        fs::copy(std::env::current_exe()?, &wrapper).context("copying the wrapper")?;
        let mut suite = Self {
            fence,
            words: words::of(&copied_home)?,
            go_tests: work.join("suite.test"),
            targets: work.join("suite.mage"),
            environment: environment(&copied_home)?,
            path: path_without_engine(&work.join("path"))?,
            home: copied_home,
            source,
            nobody,
            wrapper,
            release,
            tests: Vec::new(),
            files: Vec::new(),
        };
        suite.build()?;
        suite.tests = suite.list()?;
        suite.files = suite.read_files()?;
        Ok(suite)
    }

    /// Reads the suite's source files, to say of a word that no test ran which
    /// tests name it.
    fn read_files(&self) -> Result<Vec<(String, Vec<String>)>> {
        let mut files = Vec::new();
        for entry in fs::read_dir(self.source.join(MAGEFILES))? {
            let path = entry?.path();
            if path.extension() != Some("go".as_ref()) {
                continue;
            }
            let text = fs::read_to_string(&path)?;
            let tests = self
                .tests
                .iter()
                .filter(|test| text.contains(&test.declaration()))
                .map(|test| test.name.clone())
                .collect();
            files.push((text, tests));
        }
        Ok(files)
    }

    /// The tests in the files that hold a word's name as a string.
    pub fn tests_naming(&self, word: &str) -> impl Iterator<Item = &str> {
        let name = format!("\"{word}\"");
        self.files
            .iter()
            .filter(move |(text, _)| text.contains(&name))
            .flat_map(|(_, tests)| tests.iter().map(String::as_str))
    }

    fn build(&self) -> Result<()> {
        let go = |arguments: &[&str], output: &Path, last: &[&str]| -> Result<()> {
            let mut command = self.command(Path::new("go"), &self.source);
            command.args(arguments).arg(output).args(last);
            printed(&mut command).map(drop).context(
                "building the suite without the network; `go mod download` in the checkout \
                 fetches what it needs",
            )
        };
        go(
            &["test", "-tags", "mage", "-c", "-o"],
            &self.go_tests,
            &["./magefiles"],
        )?;
        go(&["run", MAGE, "-compile"], &self.targets, &[])
    }

    fn list(&self) -> Result<Vec<Test>> {
        let listed = printed(
            self.command(&self.go_tests, &self.source.join(MAGEFILES))
                .args(["-test.list", ".*"]),
        )?;
        let go_tests = listed.lines().map(|line| (line, Part::GoTest));
        let listed = printed(self.command(&self.targets, &self.source).arg("-l"))?;
        let targets = listed
            .lines()
            .filter_map(|line| line.split_whitespace().next())
            .filter(|name| name.starts_with(INTEGRATION))
            .filter(|name| NO_TESTS.iter().all(|(left_out, _)| left_out != name))
            .map(|name| (name, Part::Target));
        let tests: Vec<Test> = go_tests
            .chain(targets)
            .map(|(name, part)| Test {
                name: name.to_owned(),
                part,
            })
            .collect();
        ensure!(!tests.is_empty(), "the suite lists no test");
        Ok(tests)
    }

    /// A command behind the fence, in `directory`, with the environment of every
    /// test and no other variable.
    fn command(&self, program: &Path, directory: &Path) -> Command {
        let mut command = self.fence.command(program);
        command
            .env_clear()
            .envs(&self.environment)
            .env("PATH", &self.path)
            .env("HOME", &self.nobody)
            .current_dir(directory)
            .stdin(Stdio::null());
        command
    }

    /// Runs one test on `engine`, with its files in `directory`, of which the
    /// records stay.
    ///
    /// # Errors
    ///
    /// Returns an error when the test cannot be started, and when `stop` was set
    /// while it ran.
    pub fn run(
        &self,
        test: &Test,
        engine: &Engine,
        directory: &Path,
        stop: &AtomicBool,
    ) -> Result<Outcome> {
        let station = Station::lay_down(directory, &self.wrapper, engine)?;
        let (home, scratch) = (directory.join("home"), directory.join("tmp"));
        fs::create_dir_all(&home)?;
        fs::create_dir_all(&scratch)?;
        let source = directory.join(SOURCE);
        let beside = source.parent().context("a clone lies in a directory")?;
        clone(&self.source, "--shared", &self.release, &source)?;
        lay_beside(beside, &self.home)?;
        let mut command = match test.part {
            Part::GoTest => {
                let mut command = self.command(&self.go_tests, &source.join(MAGEFILES));
                command
                    .arg(format!("-test.run=^{}$", test.name))
                    .args(["-test.v", "-test.timeout=0"]);
                command
            }
            Part::Target => {
                let mut command = self.command(&self.targets, &source);
                command.arg(&test.name);
                command
            }
        };
        let mut path = station.bin().into_os_string();
        path.push(":");
        path.push(&self.path);
        let log = directory.join("log");
        let output = File::create(&log)?;
        command
            .env("PATH", path)
            .env("HOME", &home)
            .env("GH_CONFIG_DIR", home.join("gh"))
            .env("TMPDIR", &scratch)
            .stdout(output.try_clone()?)
            .stderr(output);
        let ended = wait(&mut command, stop)?;
        let said = String::from_utf8_lossy(&fs::read(&log)?).into_owned();
        // Best effort: a leftover costs only room, and goes with the work
        // directory.
        for left in [scratch.as_path(), &home, beside, &station.aside()] {
            let _ = fs::remove_dir_all(left);
        }
        Ok(match ended {
            Some(passed) => outcome(passed, &said),
            None => Outcome::Failed(format!("ran longer than {HANGS_AFTER:?}")),
        })
    }
}

/// Waits for a test, which has a process group of its own, and ends the group
/// when the test hangs. Returns whether the test passed, or none when it hung.
fn wait(command: &mut Command, stop: &AtomicBool) -> Result<Option<bool>> {
    let mut child = command
        .process_group(0)
        .spawn()
        .context("starting a test")?;
    let group = format!("-{}", child.id());
    let tell = |signal: &str| {
        // The group can have ended on its own.
        let _ = Command::new(KILL)
            .args([signal, "--", &group])
            .stderr(Stdio::null())
            .status();
    };
    let started = Instant::now();
    let mut told = None;
    loop {
        if let Some(status) = child.try_wait()? {
            if stop.load(Ordering::Relaxed) {
                bail!("stopped");
            }
            return Ok(told.is_none().then_some(status.success()));
        }
        match told {
            None if stop.load(Ordering::Relaxed) || started.elapsed() > HANGS_AFTER => {
                tell("-TERM");
                told = Some(Instant::now());
            }
            Some(at) if at.elapsed() > ENDS_WITHIN => tell("-KILL"),
            _ => {}
        }
        thread::sleep(Duration::from_millis(20));
    }
}

/// Reads a test's outcome from its exit and from what it printed.
fn outcome(passed: bool, said: &str) -> Outcome {
    let skipped = said.lines().any(|line| line.starts_with("--- SKIP: "));
    let not_here = NOT_HERE
        .iter()
        .find(|(phrase, _)| said.contains(phrase))
        .map(|(_, what)| (*what).to_owned());
    match (passed, skipped) {
        (true, true) => Outcome::NotRun(not_here.unwrap_or_else(|| reason(said))),
        (true, false) => Outcome::Passed,
        (false, _) => match not_here {
            Some(what) => Outcome::NotRun(what),
            None => Outcome::Failed(reason(said)),
        },
    }
}

/// The line of a test's output that says why it did not pass: the first message
/// of a Go test, which names its place, or the error of a target.
fn reason(said: &str) -> String {
    let message = |line: &&str| {
        line.trim_start()
            .split_once(": ")
            .is_some_and(|(place, _)| place.contains("_test.go:"))
    };
    said.lines()
        .find(message)
        .or_else(|| said.lines().find(|line| line.starts_with("Error: ")))
        .or_else(|| said.lines().last())
        .map_or("it printed nothing", str::trim)
        .to_owned()
}

/// Clones the checkout at the release's tag, without a way back to it. `objects`
/// is the flag that says how the clone gets at the objects.
fn clone(checkout: &Path, objects: &str, release: &str, target: &Path) -> Result<()> {
    let git = |directory: Option<&Path>, arguments: &[&str]| {
        let mut command = Command::new("git");
        if let Some(directory) = directory {
            command.arg("-C").arg(directory);
        }
        command.args(arguments);
        command
    };
    printed(
        git(None, &["clone", "--quiet", "--no-checkout", objects])
            .arg(checkout)
            .arg(target),
    )
    .with_context(|| format!("cloning {}", checkout.display()))?;
    printed(&mut git(
        Some(target),
        &["checkout", "--quiet", "--detach", release],
    ))
    .with_context(|| {
        format!(
            "{} does not hold the installed release {release}; fetch its tags",
            checkout.display()
        )
    })?;
    printed(&mut git(Some(target), &["remote", "remove", "origin"])).map(drop)
}

/// Makes what the Go tests look for beside the suite before they run a word: a
/// directory named as the Go engine's command, and the engine's library, which
/// the release holds. There is no source in it.
fn lay_beside(parent: &Path, home: &Path) -> Result<()> {
    let engine = parent.join(GO_ENGINE);
    fs::create_dir_all(engine.join(GO_ENGINE_COMMAND))?;
    let library = home.join(LIBRARY);
    copy_tree(&library.join(LIBRARY_TOOLS), &engine.join(LIBRARY_TOOLS))
}

/// The variables of every test, made from nothing: what Go needs to build from
/// what is here already, the installed mode, and the names in [`KEPT`].
fn environment(home: &Path) -> Result<BTreeMap<OsString, OsString>> {
    let mut environment = BTreeMap::new();
    for name in KEPT {
        // The platform's own settings, which no flag of this command repeats.
        if let Some(value) = std::env::var_os(name) {
            environment.insert(name.into(), value);
        }
    }
    let go = printed(Command::new("go").args(["env", "GOMODCACHE", "GOCACHE"]))?;
    let mut go = go.lines();
    for name in ["GOMODCACHE", "GOCACHE"] {
        let value = go.next().with_context(|| format!("go names no {name}"))?;
        environment.insert(name.into(), value.into());
    }
    for (name, value) in [
        ("GOPROXY", "off"),
        ("GOTOOLCHAIN", "local"),
        ("GIT_TERMINAL_PROMPT", "0"),
    ] {
        environment.insert(name.into(), value.into());
    }
    for name in INSTALLED {
        environment.insert(name.into(), home.into());
    }
    Ok(environment)
}

/// This process's `PATH`, with no engine on it: a directory that holds one is
/// replaced by links to the rest of it. A run that does not find the wrapper then
/// finds nothing, and not an engine that nobody compares.
fn path_without_engine(links: &Path) -> Result<OsString> {
    let path = std::env::var_os("PATH").context("there is no PATH")?;
    let mut directories = Vec::new();
    for (number, directory) in std::env::split_paths(&path).enumerate() {
        if !directory.join(wrapper::NAME).exists() {
            directories.push(directory);
            continue;
        }
        let replacement = links.join(number.to_string());
        fs::create_dir_all(&replacement)?;
        for entry in fs::read_dir(&directory)? {
            let entry = entry?;
            if entry.file_name() != wrapper::NAME {
                std::os::unix::fs::symlink(entry.path(), replacement.join(entry.file_name()))?;
            }
        }
        directories.push(replacement);
    }
    Ok(std::env::join_paths(directories)?)
}

/// Copies a directory of plain files and directories.
fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from).with_context(|| format!("listing {}", from.display()))? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)
                .with_context(|| format!("copying {}", entry.path().display()))?;
        }
    }
    Ok(())
}

/// Runs a command that has to succeed and returns what it printed.
fn printed(command: &mut Command) -> Result<String> {
    let output = command
        .output()
        .with_context(|| format!("starting {command:?}"))?;
    ensure!(
        output.status.success(),
        "{command:?} failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_that_wants_something_that_is_not_here_did_not_run() {
        let cases = [
            (true, "--- PASS: TestA (0.1s)\nPASS\n", Outcome::Passed),
            (
                true,
                "    a_test.go:9: no git\n--- SKIP: TestA (0.1s)\nPASS\n",
                Outcome::NotRun("a_test.go:9: no git".to_owned()),
            ),
            (
                true,
                "    kernel_test.go:21: no declarative-agents checkout beside this repository\n\
                 --- SKIP: TestA (0.1s)\nPASS\n",
                Outcome::NotRun(NO_GO_ENGINE.to_owned()),
            ),
            (
                false,
                "Error: gh is not logged in (exit status 1); gh auth login logs in\n",
                Outcome::NotRun(NO_GITHUB.to_owned()),
            ),
            (
                false,
                "=== RUN   TestA\n    a_test.go:9: the word ended in Failed\n--- FAIL: TestA (0.1s)\n",
                Outcome::Failed("a_test.go:9: the word ended in Failed".to_owned()),
            ),
            (
                false,
                "a target\nError: integration:install failed:\n  it did not\n",
                Outcome::Failed("Error: integration:install failed:".to_owned()),
            ),
            (false, "", Outcome::Failed("it printed nothing".to_owned())),
        ];
        for (passed, said, want) in cases {
            assert_eq!(outcome(passed, said), want, "{said}");
        }
    }

    #[test]
    fn a_test_is_found_by_its_function_in_the_source() {
        let declared = |name: &str, part| {
            Test {
                name: name.to_owned(),
                part,
            }
            .declaration()
        };
        assert_eq!(declared("TestA", Part::GoTest), "func TestA(t *testing.T)");
        assert_eq!(
            declared("integration:cleanUp", Part::Target),
            "func (Integration) CleanUp("
        );
    }
}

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

//! `cargo xtask compare`: whether each word of a sprint-weaver release does the
//! same on two engines (st024-two-engines-compared).
//!
//! sprint-weaver's own suite starts the words. Its assertions show that each
//! engine is good enough for the suite. This comparison shows whether the two
//! took the same way: for each run of a word, child runs included, it holds the
//! transitions, the report, the last two lines of standard error, and the exit of
//! one engine against those of the other. The model of a word is a script of the
//! suite, which answers whatever it is asked. So what the run sends to the model is
//! held against the other engine's, too (st036-every-word-the-same R1.2).
//!
//! How it works, in the order of a run:
//!
//! 1. [`suite`] clones the suite at the release's tag into a directory of its
//!    own, builds it, and lists its tests.
//! 2. Each test runs as a process of its own, first on one engine and then on the
//!    other, so that two runs that are compared are close in time and no other
//!    test's run is taken for one of them. Several tests run side by side.
//! 3. Each test finds, first on its `PATH`, its own file of [`wrapper`], which is
//!    named `agent-kernel`, starts the engine, and keeps a [`record`] of the run.
//!    So the directory a record lies in says which test it belongs to, also for a
//!    child run whose environment the test made itself.
//! 4. Where the run asks a model, the wrapper finds its [`binding`], points it at a
//!    [`relay`] to the suite's stand-in for as long as the run lasts, and keeps each
//!    request.
//! 5. [`taken_out`] removes what differs between two runs of one engine, and
//!    [`pairing`] puts each run beside its counterpart in the same test on the
//!    other engine and finds the first difference. [`body`] finds the one between
//!    two requests.
//! 6. [`table`] gives each word its row. A word is the same when at least one run
//!    of it was compared and none differs.
//!
//! No credential reaches a test: its environment is made from nothing, its home
//! directory is empty, and [`fence`] keeps every process of the suite from
//! connecting to another machine.
//!
//! With one program as both engines the command has to call no word different.
//! That is how the list in [`taken_out`] is checked.

mod binding;
mod body;
mod engine;
mod fence;
mod pairing;
mod record;
mod relay;
mod suite;
mod table;
mod taken_out;
mod words;
pub mod wrapper;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, anyhow, bail, ensure};
use caramel_oxide_chooser::Prefix;
use signal_hook::consts::{SIGINT, SIGTERM};

use engine::Engine;
use fence::Fence;
use pairing::{Comparable, Subject};
use record::Run;
use suite::{Outcome, Suite, Test};
use table::{Table, Tested};
use taken_out::Circumstances;

pub use fence::{TRIAL, try_from_behind};

/// The checkout read when none is named, beside this repository.
const DEFAULT_CHECKOUT: &str = "../sprint-weaver";

/// Where sprint-weaver's install.sh puts a release, under the home directory.
const DEFAULT_HOME: &str = ".local/share/sprint-weaver";

/// This repository's engine, beside this binary in cargo's target directory.
const OWN_ENGINE: &str = "caramel-oxide";

/// Where the table goes, under the workspace's root.
const DEFAULT_TABLE: &str = "target/compare.md";

/// What `cargo xtask compare` takes.
#[derive(Debug, clap::Args)]
pub struct Options {
    /// The checkout of sprint-weaver (sdlc-manager before 2026-12-05) whose suite
    /// runs, at the tag of the release in the home [default: the one beside this
    /// repository].
    #[arg(long = "sdlc-manager", alias = "sprint-weaver")]
    sprint_weaver: Option<PathBuf>,

    /// The home with the installed release [default: ~/.local/share/sprint-weaver].
    #[arg(long)]
    home: Option<PathBuf>,

    /// An engine, at most two. One is compared with the agent-kernel on the PATH
    /// [default: the caramel-oxide that cargo built beside this program]. The
    /// choosing program of an install stands for the Go engine behind it.
    #[arg(long = "engine", value_name = "PROGRAM")]
    engines: Vec<PathBuf>,

    /// Compare this word alone: every test runs on the first engine, and on the
    /// second one only those in which such a word ran. Can be given again.
    #[arg(long = "word", value_name = "NAME")]
    words: Vec<String>,

    /// Run this test of the suite alone. Can be given again.
    #[arg(long = "test", value_name = "NAME")]
    tests: Vec<String>,

    /// How many tests run side by side [default: half of the processors].
    #[arg(long)]
    jobs: Option<usize>,

    /// Where the table goes beside standard output [default: target/compare.md].
    #[arg(long)]
    output: Option<PathBuf>,

    /// An empty or new directory outside any repository to lay the suite down in,
    /// and to leave with the records of every run [default: a temporary one, which
    /// stays only when something differs].
    #[arg(long)]
    work: Option<PathBuf>,
}

/// Runs the suite on both engines and prints the table.
///
/// # Errors
///
/// Returns an error when the suite cannot run, and when a word differs or a test
/// ended otherwise on the second engine, which the table has shown before.
pub fn compare(options: &Options) -> Result<()> {
    let root = crate::workspace_root();
    let engines = engines(&options.engines, env::var_os("PATH"))?;
    let home = match &options.home {
        Some(home) => home.clone(),
        // The platform's own setting, as install.sh reads it.
        None => env::home_dir()
            .context("there is no home directory, so name the release's with --home")?
            .join(DEFAULT_HOME),
    };
    let checkout = options
        .sprint_weaver
        .clone()
        .unwrap_or_else(|| root.join(DEFAULT_CHECKOUT));
    let fence = Fence::find()?;
    fence.hold(&env::current_exe()?)?;
    let stop = stopped_by_signals()?;
    let work = Work::lay_down(options.work.as_deref())?;
    let suite = Suite::lay_down(&work.path, &checkout, &home, fence)?;
    let tests = chosen(&suite, options)?;
    let jobs = options
        .jobs
        .unwrap_or_else(|| thread::available_parallelism().map_or(1, |all| all.get() / 2))
        .max(1);
    eprintln!(
        "compare: {} words of {}, {} tests, {jobs} at a time, in {}",
        suite.words.len(),
        suite.release,
        tests.len(),
        work.path.display()
    );

    let names = names(&engines);
    let both = Both {
        suite: &suite,
        engines: &engines,
        names: &names,
        words: &options.words,
        work: &work.path,
        stop: &stop,
    };
    let written = last_written(&engines)?;
    let table = run_all(&both, &tests, jobs)?;
    ensure!(
        last_written(&engines)? == written,
        "{} or {} was replaced while the tests ran, so the runs are not of two engines",
        engines[0].program.display(),
        engines[1].program.display()
    );
    let mut text = String::new();
    table.markdown(&mut text)?;
    print!("{text}");
    let output = options
        .output
        .clone()
        .unwrap_or_else(|| root.join(DEFAULT_TABLE));
    fs::write(&output, &text).with_context(|| format!("writing {}", output.display()))?;

    let (words, profiles, endings) = (
        table.different(),
        table.other_profiles().len(),
        table.ended_otherwise().len(),
    );
    if words + profiles + endings > 0 {
        let records = work.keep();
        bail!(
            "{words} words differ, {profiles} profiles of the suite's own, and {endings} tests \
             ended otherwise; the records are in {}",
            records.display()
        );
    }
    Ok(())
}

/// The two engines the options name, where `path` is the `PATH`.
fn engines(named: &[PathBuf], path: Option<OsString>) -> Result<[Engine; 2]> {
    let on_the_path = || {
        let path = path.context("there is no PATH")?;
        env::split_paths(&path)
            .map(|directory| directory.join(wrapper::NAME))
            .find(|program| program.is_file())
            .with_context(|| format!("no {} on the PATH", wrapper::NAME))
    };
    let own = || {
        let program = env::current_exe()?.with_file_name(OWN_ENGINE);
        ensure!(
            program.is_file(),
            "there is no {}: build it, or name another engine with --engine",
            program.display()
        );
        Ok(program)
    };
    let (first, second) = match named {
        [] => (on_the_path()?, own()?),
        [second] => (on_the_path()?, second.clone()),
        [first, second] => (first.clone(), second.clone()),
        more => bail!("{} engines are named, and two are compared", more.len()),
    };
    let [first, second] = [first, second].map(behind_the_chooser);
    Ok([Engine::at(&first?)?, Engine::at(&second?)?])
}

/// Returns `program`, or the Go engine, `air-apparent` beside it, when it is a
/// choosing program. That one starts either engine, by the repository it is in
/// (st030-tpm-starts-the-rust-engine R1.6, ARCHITECTURE decision 17).
fn behind_the_chooser(program: PathBuf) -> Result<PathBuf> {
    // What cannot be read is no engine either, which is said where it is asked for
    // its version.
    if !caramel_oxide_chooser::is_program(&program).unwrap_or(false) {
        return Ok(program);
    }
    let engine = Prefix::of(&program)?.engine(caramel_oxide_chooser::Engine::AirApparent);
    eprintln!(
        "compare: {} is a choosing program, so the Go engine that it would start is compared, {}",
        program.display(),
        engine.display()
    );
    Ok(engine)
}

/// When each engine's program was written. Another build can have the same
/// version.
fn last_written(engines: &[Engine; 2]) -> Result<[SystemTime; 2]> {
    let [first, second] = engines.each_ref().map(|engine| {
        fs::metadata(&engine.program)
            .and_then(|program| program.modified())
            .with_context(|| format!("reading {}", engine.program.display()))
    });
    Ok([first?, second?])
}

/// The names the table gives the engines: their versions, told apart when both
/// are one program.
fn names(engines: &[Engine; 2]) -> [String; 2] {
    let [first, second] = engines.each_ref().map(|engine| engine.version.clone());
    if first == second {
        [format!("{first} (first)"), format!("{second} (second)")]
    } else {
        [first, second]
    }
}

/// The tests the options choose.
fn chosen<'a>(suite: &'a Suite, options: &Options) -> Result<Vec<&'a Test>> {
    for word in &options.words {
        ensure!(
            suite.words.contains(word),
            "{} has no word {word}",
            suite.release
        );
    }
    for name in &options.tests {
        ensure!(
            suite.tests.iter().any(|test| test.name == *name),
            "the suite has no test {name}"
        );
    }
    Ok(suite
        .tests
        .iter()
        .filter(|test| options.tests.is_empty() || options.tests.contains(&test.name))
        .collect())
}

/// What is set when a signal tells this command to end. The tests have process
/// groups of their own, so it has to end them, and to remove what it laid down.
fn stopped_by_signals() -> Result<Arc<AtomicBool>> {
    let stop = Arc::new(AtomicBool::new(false));
    for signal in [SIGINT, SIGTERM] {
        signal_hook::flag::register(signal, Arc::clone(&stop))?;
    }
    Ok(stop)
}

/// Runs every test on both engines, several side by side, and judges the words.
fn run_all(both: &Both, tests: &[&Test], jobs: usize) -> Result<Table> {
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..jobs.min(tests.len()) {
            scope.spawn(|| {
                while !both.stop.load(Ordering::Relaxed)
                    && let Some(test) = tests.get(next.fetch_add(1, Ordering::Relaxed))
                {
                    let result = both
                        .run(test)
                        .with_context(|| format!("the test {}", test.name));
                    if result.is_err() {
                        both.stop.store(true, Ordering::Relaxed);
                    }
                    if let Ok(mut results) = results.lock() {
                        results.push(result);
                        eprintln!("compare: {}/{} {}", results.len(), tests.len(), test.name);
                    }
                }
            });
        }
    });
    let results = results
        .into_inner()
        .map_err(|_| anyhow!("a test's thread ended in a panic"))?;
    let mut took = [Duration::ZERO; 2];
    let mut tested = Vec::new();
    // The first error is the one that stopped the others.
    for result in results {
        let (test, times) = result?;
        for (all, time) in took.iter_mut().zip(times) {
            *all += time;
        }
        tested.push(test);
    }
    ensure!(!both.stop.load(Ordering::Relaxed), "stopped");
    tested.sort_by(|one, other| one.name.cmp(&other.name));

    let rows = both
        .suite
        .words
        .iter()
        .filter(|word| both.words.is_empty() || both.words.contains(word))
        .map(|word| {
            let why_not = || why_not_run(word, both.suite, &tested);
            (word.clone(), table::judge(word, &tested, why_not))
        })
        .collect();
    Ok(Table {
        release: both.suite.release.clone(),
        engines: both.names.clone(),
        took,
        jobs,
        rows,
        tested,
    })
}

/// Says why no test started a word: which tests name it in their source and did
/// not run, with their reasons, or that none does.
fn why_not_run(word: &str, suite: &Suite, tested: &[Tested]) -> String {
    /// How many tests a reason names.
    const NAMED: usize = 3;
    let naming: BTreeSet<&str> = suite.tests_naming(word).collect();
    let mut reasons: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for test in tested {
        if let Outcome::NotRun(reason) | Outcome::Failed(reason) = &test.first
            && naming.contains(test.name.as_str())
        {
            reasons
                .entry(table::without_place(reason))
                .or_default()
                .push(&test.name);
        }
    }
    if reasons.is_empty() {
        return "no test starts it on an engine".to_owned();
    }
    let reasons: Vec<String> = reasons
        .into_iter()
        .map(|(reason, tests)| {
            let more = match tests.len().saturating_sub(NAMED) {
                0 => String::new(),
                more => format!(" and {more} more"),
            };
            let named = tests[..tests.len().min(NAMED)].join(", ");
            format!("{named}{more} ({reason})")
        })
        .collect();
    format!(
        "no test that ran starts it; of those that name it, these did not run: {}",
        reasons.join("; ")
    )
}

/// What every test needs to run on both engines.
struct Both<'a> {
    suite: &'a Suite,
    engines: &'a [Engine; 2],
    names: &'a [String; 2],
    words: &'a [String],
    work: &'a Path,
    stop: &'a AtomicBool,
}

impl Both<'_> {
    /// Runs one test on the first engine and then on the second, and compares the
    /// runs in it.
    fn run(&self, test: &Test) -> Result<(Tested, [Duration; 2])> {
        let (first, runs, time) = self.run_on(0, test)?;
        let mut tested = Tested {
            name: test.name.clone(),
            first,
            second: None,
            compared: Vec::new(),
        };
        let is_chosen = |run: &Comparable| match &run.subject {
            Subject::Word(word) => self.words.contains(word),
            Subject::Profile(_) => false,
        };
        if !self.words.is_empty() && !runs.iter().any(is_chosen) {
            return Ok((tested, [time, Duration::ZERO]));
        }
        let (second, other_runs, other_time) = self.run_on(1, test)?;
        tested.second = Some(second);
        tested.compared = pairing::compare(&runs, &other_runs, self.names);
        Ok((tested, [time, other_time]))
    }

    fn run_on(&self, engine: usize, test: &Test) -> Result<(Outcome, Vec<Comparable>, Duration)> {
        let directory = self
            .work
            .join(["first", "second"][engine])
            .join(test.name.replace(':', "."));
        let from = SystemTime::now();
        let outcome = self
            .suite
            .run(test, &self.engines[engine], &directory, self.stop)?;
        let until = SystemTime::now();
        let here = Circumstances::new(&directory, from, until);
        let runs = Run::read_all(&suite::records(&directory))?
            .into_iter()
            .filter_map(|run| Comparable::new(run, &self.suite.words, &here))
            .collect();
        Ok((
            outcome,
            runs,
            until.duration_since(from).unwrap_or_default(),
        ))
    }
}

/// The directory the suite is laid down in.
struct Work {
    path: PathBuf,
    /// Whether it goes when the command ends.
    temporary: std::cell::Cell<bool>,
}

impl Work {
    /// Makes the directory. It must not lie in a git repository: a test that runs
    /// a word where there is no repository would find that one.
    fn lay_down(named: Option<&Path>) -> Result<Self> {
        let path = match named {
            Some(path) => path.to_owned(),
            None => env::temp_dir().join(format!("caramel-oxide-compare-{}", std::process::id())),
        };
        fs::create_dir_all(&path).with_context(|| format!("making {}", path.display()))?;
        let path = path.canonicalize()?;
        ensure!(
            fs::read_dir(&path)?.next().is_none(),
            "{} is not empty",
            path.display()
        );
        let repository = Command::new("git")
            .arg("-C")
            .arg(&path)
            .args(["rev-parse", "--show-toplevel"])
            .output()?;
        ensure!(
            !repository.status.success(),
            "{} lies in the repository {}, and the suite's tests would find it",
            path.display(),
            String::from_utf8_lossy(&repository.stdout).trim()
        );
        Ok(Self {
            path,
            temporary: std::cell::Cell::new(named.is_none()),
        })
    }

    /// Leaves the directory for a reader and says where it is.
    fn keep(&self) -> &Path {
        self.temporary.set(false);
        &self.path
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        if self.temporary.get() {
            // Best effort: it lies among the machine's temporary files.
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

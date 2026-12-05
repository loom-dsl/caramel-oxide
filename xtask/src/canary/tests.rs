// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The command in a prefix of the test's own, with scripts in the place of the
//! programs and of the build (st030-tpm-starts-the-rust-engine AC2). What puts a
//! repository on the list and takes it off is tested in tests/moves.rs.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, File, FileTimes, Permissions};
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ::canary::log::{Begun, Chooser, Exit, append};
use ::canary::{Engine, INHERITED, NAMED, Prefix, State};
use anyhow::{Result, bail};
use tempfile::TempDir;

use super::checkout::{self, Built, Commit};
use super::starts::Since;
use super::{off, on, status};
use crate::{git, version};

mod moves;

const GO: &str = "agent-kernel version v0.1 (commit a, built b)";
const LATER_GO: &str = "agent-kernel version v0.2 (commit c, built d)";

const TPM: &str = "git@github.com:mesh-intelligence/tpm.git";

/// A prefix with the Go engine in it, and a checkout whose commit is in origin/main.
struct Home {
    dir: TempDir,
    prefix: Prefix,
    checkout: PathBuf,
    commit: String,
}

/// A file as `off` has to leave it: its text, its mode, and when it was written.
type AsItWas = (Vec<u8>, u32, SystemTime);

impl Home {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("a directory");
        let root = dir.path().canonicalize().expect("it is there");
        let prefix = Prefix::new(root.join("prefix"));
        fs::create_dir_all(prefix.path().join("bin")).expect("make bin");
        let checkout = repository(&root.join("checkout"), TPM);
        git::fixture(&checkout, &["update-ref", checkout::MAIN, "HEAD"]);
        let commit = head(&checkout);
        let home = Self {
            dir,
            prefix,
            checkout,
            commit,
        };
        home.install(GO, 0o755, 1_796_305_503_500_081_560);
        home
    }

    /// Installs a Go engine as a release's installer does.
    fn install(&self, version: &str, mode: u32, nanoseconds: u64) {
        let program = self.prefix.program();
        // Best effort: there is none before the first one.
        let _ = fs::remove_file(&program);
        script(&program, &format!("echo '{version}'"));
        let file = File::open(&program).expect("open the engine");
        let written = UNIX_EPOCH + Duration::from_nanos(nanoseconds);
        let times = FileTimes::new().set_modified(written);
        file.set_times(times).expect("set its time");
        fs::set_permissions(&program, Permissions::from_mode(mode)).expect("set its mode");
    }

    fn on(&self, build: impl FnOnce(&Path, &str) -> Result<Built>) -> Result<String> {
        on(&self.prefix, &self.checkout, &name(&self.commit), build)
    }

    fn off(&self) -> Result<String> {
        off(&self.prefix)
    }

    fn status(&self, directory: &Path) -> String {
        self.status_with(directory, None, "", "")
    }

    /// The status where the environment has a variable.
    fn status_with(
        &self,
        directory: &Path,
        since: Option<&Since>,
        name: &str,
        value: &str,
    ) -> String {
        let variable = |asked: &str| (asked == name).then(|| OsString::from(value));
        let said = status::of(&self.prefix, directory, since, variable);
        said.expect("it says where the canary stands")
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir
            .path()
            .canonicalize()
            .expect("it is there")
            .join(name)
    }

    /// Each file under the prefix.
    fn files(&self) -> BTreeMap<PathBuf, AsItWas> {
        let mut files = BTreeMap::new();
        let mut open = vec![self.prefix.path().to_owned()];
        while let Some(directory) = open.pop() {
            for entry in fs::read_dir(directory).expect("read a directory") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    open.push(path);
                } else {
                    let was = as_it_is(&path);
                    files.insert(path, was);
                }
            }
        }
        files
    }
}

fn name(commit: &str) -> Commit {
    commit.parse().expect("a commit's name")
}

fn as_it_is(path: &Path) -> AsItWas {
    let file = fs::metadata(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let text = fs::read(path).expect("read the file");
    (text, file.mode(), file.modified().expect("its time"))
}

fn script(path: &Path, text: &str) {
    fs::write(path, format!("#!/bin/sh\n{text}\n")).expect("write a program");
    fs::set_permissions(path, Permissions::from_mode(0o755)).expect("make it one");
}

fn repository(path: &Path, origin: &str) -> PathBuf {
    fs::create_dir_all(path).expect("make a directory");
    git::fixture(path, &["init", "--quiet"]);
    git::fixture(path, &["remote", "add", "origin", origin]);
    commit(path, "one");
    path.to_owned()
}

fn commit(checkout: &Path, text: &str) {
    fs::write(checkout.join("file"), text).expect("write a file");
    git::fixture(checkout, &["add", "file"]);
    git::fixture(checkout, &["commit", "--quiet", "-m", text]);
}

fn head(checkout: &Path) -> String {
    let printed = git::run(checkout, &["rev-parse", "HEAD"]).expect("a commit");
    String::from_utf8_lossy(&printed).trim().to_owned()
}

/// What a build makes: caramel-oxide says its commit and loads a word as the engine
/// does, and the program has the words of the canary's and fails when somebody starts
/// it. They lie beside the checkout, since nothing here ignores a target directory.
fn made(checkout: &Path, commit: &str) -> Built {
    let target = checkout.with_file_name("target");
    fs::create_dir_all(&target).expect("make the target directory");
    let built = Built {
        caramel_oxide: target.join("caramel-oxide"),
        program: target.join("canary"),
    };
    let says = format!(
        "case $1 in --version) echo 'caramel-oxide version 0 (commit {commit})' ;; *) {} ;; esac",
        moves::LOADS
    );
    script(&built.caramel_oxide, &says);
    let program = "echo 'the canary of caramel-oxide: started'; touch \"$0.started\"";
    script(&built.program, program);
    built
}

// As a build does, which can fail.
#[expect(clippy::unnecessary_wraps)]
fn build(checkout: &Path, commit: &str) -> Result<Built> {
    Ok(made(checkout, commit))
}

fn builds_nothing(_: &Path, _: &str) -> Result<Built> {
    panic!("the build has begun")
}

#[test]
fn the_canary_goes_on_and_off_and_on_and_each_file_is_as_it_was() {
    let home = Home::new();
    let (program, share) = (home.prefix.program(), home.prefix.share());
    let engine = as_it_is(&program);
    assert_eq!(engine.1 & 0o777, 0o755);
    for _ in 0..2 {
        let said = home.on(build).expect("it goes on");
        assert!(said.starts_with("The canary is on: "), "{said}");
        assert!(said.contains(GO) && said.contains(&home.commit), "{said}");
        assert_eq!(as_it_is(&home.prefix.engine(Engine::AgentKernel)), engine);
        assert!(::canary::is_program(&program).expect("it is there"));
        let state = State::read(&home.prefix.state()).expect("a state");
        assert!(state.on);
        assert_eq!(state.version(Engine::AgentKernel), GO);
        assert_eq!(state.caramel_oxide.commit, home.commit);
        fs::write(home.prefix.log(), "a line\n").expect("write to the log");

        let mut beside = home.files();
        let said = home.off().expect("it goes off");
        assert!(said.starts_with("The canary is off: "), "{said}");
        assert_eq!(
            as_it_is(&program),
            engine,
            "the bytes, the mode, and the time"
        );
        let mut after = home.files();
        let air_apparent = beside.remove(&home.prefix.air_apparent());
        assert_eq!(air_apparent, Some(engine.clone()), "the engine itself");
        assert_eq!(
            after.keys().collect::<Vec<_>>(),
            beside.keys().collect::<Vec<_>>()
        );
        for (path, was) in beside {
            let is = after.remove(&path).expect("it is there");
            let changed = path == program || path == home.prefix.state();
            assert!(changed || is == was, "{} stays", path.display());
        }
        assert!(!State::read(&home.prefix.state()).expect("a state").on);
    }
    let names: Vec<_> = home.files().into_keys().collect();
    let all = [
        "agent-kernel",
        "canary.json",
        "caramel-oxide",
        "starts.jsonl",
    ];
    let mut want = vec![program];
    want.extend(all.map(|name| share.join(name)));
    assert_eq!(
        names, want,
        "no file is left over, and no program was started"
    );
}

#[test]
fn the_commit_may_be_shortened() {
    let home = Home::new();
    let short = name(&home.commit[..7]);
    on(&home.prefix, &home.checkout, &short, build).expect("it goes on");
    let state = State::read(&home.prefix.state()).expect("a state");
    assert_eq!(state.caramel_oxide.commit, home.commit);
    for no_name in ["main", "HEAD", "abc123", "--help", "569c1d6^"] {
        assert!(no_name.parse::<Commit>().is_err(), "{no_name}");
    }
}

#[test]
fn a_checkout_that_is_not_the_commit_is_refused_before_the_build() {
    type Change = fn(&mut Home);
    let cases: [(&str, Change, &str); 7] = [
        (
            "a changed file",
            |home| fs::write(home.checkout.join("file"), "two").expect("write"),
            "is changed, and a build of it would be of no commit:\n M file",
        ),
        (
            "a new file",
            |home| fs::write(home.checkout.join("new"), "two").expect("write"),
            "is changed, and a build of it would be of no commit:\n?? new",
        ),
        (
            "another commit, also in main",
            |home| {
                commit(&home.checkout, "two");
                git::fixture(&home.checkout, &["update-ref", checkout::MAIN, "HEAD"]);
            },
            "switch to it first",
        ),
        (
            "a commit outside main",
            |home| {
                commit(&home.checkout, "two");
                home.commit = head(&home.checkout);
            },
            "merge it, or run `git fetch origin` there when it is merged",
        ),
        (
            "a commit that is not there",
            |home| home.commit = "0123456789".to_owned(),
            "run `git fetch origin` there",
        ),
        (
            "no origin/main",
            |home| git::fixture(&home.checkout, &["update-ref", "-d", checkout::MAIN]),
            "has no origin/main: run `git fetch origin` there",
        ),
        (
            "no checkout",
            |home| home.checkout = home.path("prefix"),
            "run `git fetch origin` there",
        ),
    ];
    // Also with the canary on, which then keeps the build it has.
    for is_on in [false, true] {
        for (case, change, want) in &cases {
            let mut home = Home::new();
            if is_on {
                home.on(build).expect("it goes on");
            }
            change(&mut home);
            let before = home.files();
            let error = home.on(builds_nothing).expect_err(case);
            assert!(error.to_string().contains(want), "{case}: {error}");
            assert_eq!(home.files(), before, "{case}");
        }
    }
}

#[test]
fn a_name_without_the_go_engine_is_refused_before_the_build() {
    type Change = fn(&Home, &Path);
    let cases: [(&str, Change, &str); 5] = [
        (
            "nothing",
            |_, program| fs::remove_file(program).expect("remove"),
            " is missing, and the canary needs the Go engine there: ",
        ),
        (
            "caramel-oxide",
            |_, program| script(program, "echo 'caramel-oxide version 1'"),
            "`caramel-oxide version 1`",
        ),
        (
            "a program that says nothing",
            |_, program| script(program, "exit 1"),
            " which says `` for --version, ",
        ),
        (
            "a file that is no program",
            |_, program| {
                let mode = Permissions::from_mode(0o644);
                fs::set_permissions(program, mode).expect("chmod");
            },
            "a file that does not start (",
        ),
        (
            "a link",
            |home, program| {
                let elsewhere = home.path("elsewhere");
                fs::rename(program, &elsewhere).expect("move");
                symlink(elsewhere, program).expect("link");
            },
            " is a link or a directory, ",
        ),
    ];
    for (case, change, want) in cases {
        let home = Home::new();
        change(&home, &home.prefix.program());
        let before = home.files();
        let error = home.on(builds_nothing).expect_err(case);
        assert!(error.to_string().contains(want), "{case}: {error}");
        assert_eq!(home.files(), before, "{case}");
        assert!(!home.prefix.share().exists(), "{case}");
    }
}

#[test]
fn a_build_that_is_not_the_commit_is_not_put_in_place() {
    type Build = fn(&Path, &str) -> Result<Built>;
    let cases: [(&str, Build, &str); 5] = [
        ("a build that fails", |_, _| bail!("no build"), "no build"),
        (
            "a checkout that changes meanwhile",
            |checkout, commit| {
                fs::write(checkout.join("file"), "two")?;
                build(checkout, commit)
            },
            "the checkout changed during the build",
        ),
        (
            "a build that was told no commit",
            |checkout, _| build(checkout, "of no name"),
            "and not that it was built from ",
        ),
        (
            "a program that is not known again",
            |checkout, commit| {
                let built = made(checkout, commit);
                script(&built.program, "exit 0");
                Ok(built)
            },
            "cannot be told apart",
        ),
        (
            "a program that is not there",
            |checkout, commit| {
                let built = made(checkout, commit);
                fs::remove_file(&built.program)?;
                Ok(built)
            },
            "reading ",
        ),
    ];
    for (case, build, want) in cases {
        let home = Home::new();
        let before = home.files();
        let error = home.on(build).expect_err(case);
        assert!(format!("{error:#}").contains(want), "{case}: {error:#}");
        assert_eq!(home.files(), before, "{case}");
        assert!(!home.prefix.share().exists(), "{case}");
    }
}

#[test]
fn a_canary_that_is_on_takes_the_new_build() {
    let home = Home::new();
    home.on(build).expect("it goes on");
    let aside = home.prefix.engine(Engine::AgentKernel);
    let file = |path: &Path| fs::metadata(path).expect("it is there").ino();
    let before = file(&aside);

    commit(&home.checkout, "two");
    git::fixture(&home.checkout, &["update-ref", checkout::MAIN, "HEAD"]);
    let later = head(&home.checkout);
    let build = |checkout: &Path, commit: &str| {
        let built = made(checkout, commit);
        script(&built.program, "echo 'the canary of caramel-oxide, later'");
        Ok(built)
    };
    on(&home.prefix, &home.checkout, &name(&later), build).expect("it takes the build");
    assert_eq!(file(&aside), before, "the Go engine is the same file");
    let state = State::read(&home.prefix.state()).expect("a state");
    assert_eq!((state.on, &state.caramel_oxide.commit), (true, &later));
    let engine = fs::read_to_string(home.prefix.engine(Engine::CaramelOxide));
    assert!(engine.expect("the engine").contains(&later));
    let program = fs::read_to_string(home.prefix.program()).expect("the program");
    assert!(program.contains("later"));
}

#[test]
fn a_command_that_stops_halfway_leaves_an_engine_under_the_name() {
    let home = Home::new();
    let before = as_it_is(&home.prefix.program());
    let bin = home.prefix.path().join("bin");
    let mode = |mode| fs::set_permissions(&bin, Permissions::from_mode(mode)).expect("chmod");
    mode(0o555);
    let error = home.on(build).expect_err("the name cannot change");
    assert!(error.to_string().starts_with("putting "), "{error}");
    assert_eq!(as_it_is(&home.prefix.program()), before);
    mode(0o755);
    home.on(build).expect("it goes on");
    mode(0o555);
    home.off().expect_err("the name cannot change");
    assert!(::canary::is_program(&home.prefix.program()).expect("it is there"));
    mode(0o755);
    home.off().expect("it goes off");
    assert_eq!(as_it_is(&home.prefix.program()), before);
}

#[test]
fn an_install_over_the_program_is_noticed_and_stays() {
    for then_on in [false, true] {
        let home = Home::new();
        home.on(build).expect("it goes on");
        home.install(LATER_GO, 0o700, 1_800_000_000_000_000_001);
        let later = as_it_is(&home.prefix.program());
        let said = home.status(&home.checkout);
        assert!(said.starts_with("The canary is off, though nobody turned it off: "));
        assert!(said.contains(LATER_GO), "{said}");
        if then_on {
            home.on(build).expect("it goes on again");
            assert!(::canary::is_program(&home.prefix.program()).expect("it is there"));
            assert_eq!(as_it_is(&home.prefix.engine(Engine::AgentKernel)), later);
            let state = State::read(&home.prefix.state()).expect("a state");
            assert_eq!(state.version(Engine::AgentKernel), LATER_GO);
        }
        home.off().expect("it goes off");
        assert_eq!(as_it_is(&home.prefix.program()), later);
        let said = home.status(&home.checkout);
        assert!(said.starts_with("The canary is off: "), "{said}");
    }
}

#[test]
fn a_canary_that_is_off_stays_as_it_is() {
    let home = Home::new();
    let before = home.files();
    for _ in 0..2 {
        let said = home.off().expect("there is nothing to do");
        let want = "The canary is off already, and nothing was changed: ";
        assert!(said.starts_with(want) && said.contains(GO), "{said}");
        assert_eq!(home.files(), before);
    }
    home.on(build).expect("it goes on");
    home.off().expect("it goes off");
    let before = home.files();
    assert!(
        home.off()
            .expect("nothing to do")
            .contains("nothing was changed")
    );
    assert_eq!(home.files(), before);
}

#[test]
fn without_the_go_engine_the_program_stays() {
    let home = Home::new();
    home.on(build).expect("it goes on");
    let aside = home.prefix.engine(Engine::AgentKernel);
    fs::remove_file(&aside).expect("remove the engine");
    // It leads to the engine that is gone.
    fs::remove_file(home.prefix.air_apparent()).expect("remove the name");
    let before = home.files();
    for error in [home.off(), home.on(builds_nothing)] {
        let error = error.expect_err("no engine to start").to_string();
        let want = format!("{} is missing, ", aside.display());
        assert!(error.starts_with(&want), "{error}");
        assert!(
            error.contains("install a release of air-apparent"),
            "{error}"
        );
    }
    assert_eq!(home.files(), before);
    let said = home.status(&home.checkout);
    let missing = format!("- missing: {}\n", aside.display());
    assert!(
        said.starts_with("The canary is on: ") && said.contains(&missing),
        "{said}"
    );
}

#[test]
fn a_person_puts_the_engine_back_by_hand() {
    let home = Home::new();
    let engine = as_it_is(&home.prefix.program());
    home.on(build).expect("it goes on");
    let aside = home.prefix.engine(Engine::AgentKernel);
    fs::rename(&aside, home.prefix.program()).expect("as mv does");
    assert_eq!(as_it_is(&home.prefix.program()), engine);
    let said = home.status(&home.checkout);
    assert!(said.starts_with("The canary is off, though "), "{said}");
    home.on(build).expect("it goes on again");
    assert_eq!(as_it_is(&aside), engine);
    fs::remove_file(home.prefix.program()).expect("remove the program");
    home.off().expect("the name gets its engine");
    assert_eq!(as_it_is(&home.prefix.program()), engine);
}

#[test]
fn the_status_says_which_engine_answers_and_why() {
    let home = Home::new();
    let tpm = home.checkout.clone();
    let another = repository(&home.path("another"), "https://github.com/a/b");
    let says = |said: &str, directory: &Path, want: &str| {
        let want = format!("- in {}: {want}\n", directory.display());
        assert!(said.contains(&want), "{want} in {said}");
    };
    let everywhere = format!("{GO}, as in every directory, because the canary is off");
    let said = home.status(&tpm);
    let begins = format!(
        "The canary is off: {} is {GO}.\n",
        home.prefix.program().display()
    );
    assert!(said.starts_with(&begins), "{said}");
    says(&said, &tpm, &everywhere);
    assert!(said.contains("canary.json, not there\n"), "{said}");
    assert!(!said.contains("missing"), "{said}");

    home.on(build).expect("it goes on");
    let rust = format!("caramel-oxide version 0 (commit {})", home.commit);
    let said = home.status(&tpm);
    assert!(said.starts_with("The canary is on: "), "{said}");
    let origin = "because the repository's origin is mesh-intelligence/tpm, which is on the list";
    says(&said, &tpm, &format!("{rust}, {origin}"));
    for line in [
        format!("- prefix: {}\n", home.prefix.path().display()),
        format!("- state: {}\n", home.prefix.state().display()),
        format!("- build: {rust}, of commit {}\n", home.commit),
        format!("- put aside: {GO}\n"),
        format!(
            "- list: {}, not there\n",
            home.prefix.repositories().display()
        ),
        "- on the list: mesh-intelligence/tpm\n".to_owned(),
    ] {
        assert!(said.contains(&line), "{line} in {said}");
    }
    let other = "because the repository's origin is a/b, which is not on the list";
    says(&home.status(&another), &another, &format!("{GO}, {other}"));
    let nowhere = home.path("target");
    let no_repository = "because it is no repository whose origin is on github.com";
    let go = format!("{GO}, {no_repository}");
    says(&home.status(&nowhere), &nowhere, &go);
    let said = home.status_with(&tpm, None, NAMED, "agent-kernel");
    says(&said, &tpm, &format!("{GO}, because {NAMED} names it"));
    let said = home.status_with(&another, None, INHERITED, "caramel-oxide");
    let word = format!("{rust}, because {INHERITED} names it, as for what a word starts");
    says(&said, &another, &word);
    let said = home.status_with(&tpm, None, NAMED, "go");
    let refused = format!("no engine, because {NAMED} is `go`, and an engine is ");
    assert!(said.contains(&refused), "{said}");

    fs::write(home.prefix.state(), "{").expect("spoil the state");
    let said = home.status(&another);
    assert!(
        said.contains("canary.json, which cannot be read: "),
        "{said}"
    );
    assert!(said.starts_with("The canary is on: "), "{said}");

    let list = home.prefix.repositories();
    fs::write(&list, "[\"a/b\", \"c/d\"]").expect("write a list");
    let said = home.status(&another);
    let on = "because the repository's origin is a/b, which is on the list";
    says(&said, &another, &format!("{rust}, {on}"));
    let names = format!("- list: {}\n- on the list: a/b, c/d\n", list.display());
    assert!(said.contains(&names), "{said}");
    fs::write(&list, "[").expect("spoil the list");
    let said = home.status(&another);
    let unread = format!(
        "cannot read the list of the repositories, {}: ",
        list.display()
    );
    assert!(said.contains(&format!("- list: {unread}")), "{said}");
    assert!(
        said.contains(&format!("no engine, because {unread}")),
        "{said}"
    );

    let gone = home.path("gone");
    let error = status::of(&home.prefix, &gone, None, |_| None).expect_err("no directory");
    assert_eq!(error.to_string(), format!("there is no {}", gone.display()));
    let started = home.prefix.program().with_extension("started");
    assert!(!started.exists(), "the program was not started");
}

#[test]
fn the_go_engine_has_the_name_air_apparent_while_the_canary_is_on() {
    let home = Home::new();
    let name = home.prefix.air_apparent();
    for go in [GO, LATER_GO] {
        // It leads to the engine that is put aside, also when that is a later one.
        home.install(go, 0o755, 1_800_000_000_000_000_001);
        for _ in 0..2 {
            let said = home.on(build).expect("it goes on, or takes the new build");
            let want = format!("{} is the Go engine itself.\n", name.display());
            assert!(said.contains(&want), "{said}");
            assert_eq!(version::of(&name).expect("it starts"), go);
        }
    }
    let said = home.off().expect("it goes off");
    assert!(
        said.contains(&format!("{} is gone.", name.display())),
        "{said}"
    );
    assert!(fs::symlink_metadata(&name).is_err());

    // Also when an install has turned the canary off, and nothing says it was on.
    home.on(build).expect("it goes on again");
    home.install(GO, 0o755, 1_800_000_000_000_000_001);
    fs::remove_file(home.prefix.state()).expect("lose the state");
    home.off().expect("it goes off");
    assert!(fs::symlink_metadata(&name).is_err());
}

#[test]
fn a_file_of_the_name_air_apparent_from_elsewhere_stays() {
    type Put = fn(&Home, &Path);
    let cases: [(&str, Put); 3] = [
        ("a program", |_, name| script(name, "echo mine")),
        ("the same engine, installed under the name", |home, name| {
            fs::copy(home.prefix.program(), name).expect("copy the engine");
        }),
        ("a link", |home, name| {
            symlink(home.path("gone"), name).expect("link");
        }),
    ];
    for (case, put) in cases {
        let home = Home::new();
        let name = home.prefix.air_apparent();
        put(&home, &name);
        let is = || (fs::read_link(&name).ok(), fs::read(&name).ok());
        let was = is();
        let stays = format!(
            "{} is a file that this command did not put there, and it stays.",
            name.display()
        );
        for said in [home.on(build), home.on(build), home.off()] {
            let said = said.expect(case);
            assert!(said.contains(&stays), "{case}: {said}");
            assert_eq!(is(), was, "{case}");
        }
    }
}

/// Writes a start of `word` to the log.
fn start(home: &Home, at: &str, who: Chooser, engine: Engine, word: &str, exit: Exit, took: u64) {
    let begun = Begun {
        time: format!("2026-12-03T{at}Z"),
        engine,
        version: None,
        chosen_by: who,
        profile: Some(format!("/r/.sprint-weaver/agents/{word}/profile.yaml")),
        directory: "/r".to_owned(),
    };
    let start = begun.ended(exit, Duration::from_millis(took));
    append(&home.prefix.log(), &start).expect("write to the log");
}

#[test]
fn the_status_sums_up_the_log() {
    use Chooser::{Person, Repository, Word};
    use Engine::{AgentKernel, CaramelOxide};
    use Exit::{Signal, Status};

    let home = Home::new();
    let empty = home.status(&home.checkout);
    assert!(empty.ends_with("holds 0 starts: 0 by a person or a skill, and 0 by a word.\n"));

    home.on(build).expect("it goes on");
    let (done, refused) = (Status(0), Status(2));
    start(
        &home,
        "10:00:00.000",
        Repository,
        CaramelOxide,
        "pop",
        refused,
        900,
    );
    start(
        &home,
        "10:00:01.000",
        Repository,
        CaramelOxide,
        "pop",
        done,
        100,
    );
    start(
        &home,
        "10:00:01.500",
        Repository,
        CaramelOxide,
        "pop",
        Signal(15),
        61_005,
    );
    start(
        &home,
        "10:00:02.000",
        Word,
        CaramelOxide,
        "corpus-read",
        done,
        10,
    );
    start(
        &home,
        "10:00:02.001",
        Word,
        CaramelOxide,
        "corpus-read",
        done,
        21,
    );
    start(&home, "10:00:03.000", Person, AgentKernel, "pop", done, 200);
    start(
        &home,
        "10:00:04.000",
        Repository,
        AgentKernel,
        "pop",
        done,
        400,
    );
    let said = home.status(&home.checkout);
    let holds = "holds 7 starts: 5 by a person or a skill, and 2 by a word.\n";
    assert!(said.contains(holds), "{said}");
    let table = "\
| a person | agent-kernel | pop | 2 | 0 | 1 | 0.300 s | 0.400 s |
| a person | caramel-oxide | pop | 3 | 2 | 0 | 0.900 s | 61.005 s |
| a word | caramel-oxide | corpus-read | 2 | 0 | 0 | 0.015 s | 0.021 s |
";
    assert!(said.contains(table), "{said}");

    let since: Since = "2026-12-03T10:00:01.5Z".parse().expect("a time");
    let said = home.status_with(&home.checkout, Some(&since), "", "");
    let holds = "holds 5 starts from 2026-12-03T10:00:01.500Z on: 3 by ";
    assert!(said.contains(holds), "{said}");
    assert!(said.contains("| caramel-oxide | pop | 1 | 1 | 0 | 61.005 s | 61.005 s |"));
}

#[test]
fn a_time_to_count_from_is_in_utc() {
    for time in ["2026-12-03T14:00:00Z", "2026-12-03T14:00:00.1234Z"] {
        assert!(time.parse::<Since>().is_ok(), "{time}");
    }
    for no_time in [
        "2026-12-03",
        "2026-12-03T14:00:00",
        "2026-12-03T14:00:00-05:00",
        "2026-12-03 14:00:00Z",
        "2026-12-03T14:00:00.xZ",
    ] {
        assert!(no_time.parse::<Since>().is_err(), "{no_time}");
    }
}

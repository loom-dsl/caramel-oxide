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

//! install.sh in a temporary home, over release files that the test makes and
//! serves from a file:// mirror: this build's choosing program, and a script in the
//! place of caramel-oxide (ARCHITECTURE decision 17, st038-a-published-release R2.1
//! to R2.3 and the second half of AC1, GH-329). crates/caramel-oxide-cli's
//! tests/install.rs installs the real engine in an empty home and runs a word on it.
//!
//! Each run of the installer and of the programs has an environment of its own:
//! the home, and a `PATH` of its `bin` and the system's directories alone.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use caramel_oxide_chooser::{Engine, Prefix};
use tempfile::TempDir;

/// The installer, at the root of this repository.
const INSTALL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../install.sh");

/// The choosing program of the release.
const CHOOSER: &str = env!("CARGO_BIN_EXE_caramel-oxide-chooser");

const TAG: &str = "caramel-oxide/v0.20261206.0";

const RELEASE: &str = "caramel-oxide version 0.20261206.0 (commit test)";

const GO: &str = "agent-kernel version v0.20261203.0 (commit test, built test)";

/// caramel-oxide: it names its release, loads a word unless its profile says
/// `refused`, and runs a word by saying its name and its arguments.
const ENGINE: &str = r#"#!/bin/sh
case $1 in --version) echo 'caramel-oxide version 0.20261206.0 (commit test)'; exit 0 ;; esac
for argument; do
    if [ "$argument" = --validate-config ]; then
        [ "$1" = --profile ] && grep -q refused "$2" && exit 1
        exit 0
    fi
done
echo "caramel-oxide $*"
"#;

/// The Go engine, which says its name and its arguments.
const GO_ENGINE: &str = r#"#!/bin/sh
case $1 in --version) echo 'agent-kernel version v0.20261203.0 (commit test, built test)'; exit 0 ;; esac
echo "air-apparent $*"
"#;

/// The canary's program, as the installer tells it: by the words in its file.
const CANARY: &str = "#!/bin/sh\n# the canary of caramel-oxide\necho canary \"$@\"\n";

/// A line of the canary's log, which names the Go engine agent-kernel.
const CANARY_LINE: &str = r#"{"time":"2026-12-04T10:00:00.000Z","engine":"agent-kernel","version":"agent-kernel version v0.20261203.0","chosen_by":"repository","profile":"/r/.sprint-weaver/agents/pop/profile.yaml","directory":"/r","status":0,"milliseconds":400}"#;

/// What a name or a file under the home is: a link and where it leads, or a file's
/// text and whether it is a program, or a directory.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Entry {
    Link(PathBuf),
    File(Vec<u8>, bool),
    Directory,
}

/// A machine for one test: a home, a mirror of a release, and the directory that
/// both lie in.
struct Machine {
    _dir: TempDir,
    root: PathBuf,
    home: PathBuf,
    prefix: Prefix,
    mirror: PathBuf,
}

impl Machine {
    /// An empty home, and a mirror with the release as its latest and under its tag.
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("a directory");
        let root = dir.path().canonicalize().expect("it is there");
        let home = root.join("home");
        fs::create_dir(&home).expect("make the home");
        let prefix = Prefix::new(home.join(".local"));
        let mirror = root.join("mirror");
        let made = Self {
            _dir: dir,
            root,
            home,
            prefix,
            mirror,
        };
        for place in made.places() {
            fs::create_dir_all(&place).expect("make the mirror");
            program(&place.join("caramel-oxide"), ENGINE);
            fs::copy(CHOOSER, place.join("caramel-oxide-chooser")).expect("copy the program");
            sums(&place);
        }
        made
    }

    /// A home in which the Go engine is `agent-kernel`, as air-apparent's installer
    /// leaves it.
    fn with_the_go_engine() -> Self {
        let home = Self::new();
        fs::create_dir_all(home.bin()).expect("make bin");
        program(&home.prefix.program(), GO_ENGINE);
        home
    }

    /// Where the mirror has the release: the latest, and under its tag.
    fn places(&self) -> [PathBuf; 2] {
        [
            self.mirror.join("latest/download"),
            self.mirror.join("download").join(TAG),
        ]
    }

    fn bin(&self) -> PathBuf {
        self.prefix.path().join("bin")
    }

    /// The environment of a run in the home.
    fn prepare(&self, command: &mut Command, directory: &Path) {
        let path = format!("{}:/usr/bin:/bin", self.bin().display());
        command
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", path)
            .current_dir(directory);
    }

    /// Runs install.sh from the mirror, with `arguments`.
    fn install(&self, arguments: &[&str]) -> Output {
        let mut command = Command::new("/bin/sh");
        command
            .arg(INSTALL)
            .arg(format!("--url=file://{}", self.mirror.display()))
            .args(arguments);
        self.prepare(&mut command, &self.root);
        command.output().expect("the installer runs")
    }

    /// Runs install.sh, and returns what it said, when it succeeded.
    fn installs(&self) -> String {
        let output = self.install(&[]);
        assert!(output.status.success(), "{}", shown(&output));
        assert_eq!(text(&output.stderr), "", "{}", shown(&output));
        no_links_in(&self.bin());
        no_links_in(&self.prefix.share());
        text(&output.stdout).to_owned()
    }

    /// Runs the name `name` in `bin` by the name alone, as a skill does.
    fn run(&self, name: &str, directory: &Path, arguments: &[&str]) -> Output {
        let mut command = Command::new(name);
        command.args(arguments);
        self.prepare(&mut command, directory);
        command.output().expect("the program runs")
    }

    /// What `agent-kernel --profile p` starts in `directory`.
    fn engine_in(&self, directory: &Path) -> String {
        let output = self.run("agent-kernel", directory, &["--profile", "p"]);
        assert!(output.status.success(), "{}", shown(&output));
        text(&output.stdout).to_owned()
    }

    /// Makes a repository with the origin `test/<name>`, and a word.
    fn repository(&self, name: &str) -> PathBuf {
        let path = self.root.join(name);
        let word = path.join(".sprint-weaver/agents/x");
        fs::create_dir_all(&word).expect("make a word");
        fs::create_dir_all(path.join(".sprint-weaver/agent-core")).expect("make the core root");
        fs::write(word.join("profile.yaml"), "a word\n").expect("write its profile");
        let origin = format!("https://github.com/test/{name}.git");
        for arguments in [
            &["init", "--quiet"][..],
            &["remote", "add", "origin", &origin],
        ] {
            let mut git = Command::new("git");
            git.args(arguments);
            self.prepare(&mut git, &path);
            let output = git.output().expect("git runs");
            assert!(output.status.success(), "{}", shown(&output));
        }
        path
    }

    /// Each entry under the root but the mirror.
    fn tree(&self) -> BTreeMap<PathBuf, Entry> {
        let mut tree = BTreeMap::new();
        let mut open = vec![self.root.clone()];
        while let Some(directory) = open.pop() {
            for entry in fs::read_dir(directory).expect("read a directory") {
                let path = entry.expect("an entry").path();
                if path == self.mirror {
                    continue;
                }
                let file = fs::symlink_metadata(&path).expect("it is there");
                let entry = if file.is_symlink() {
                    Entry::Link(fs::read_link(&path).expect("a link"))
                } else if file.is_dir() {
                    open.push(path.clone());
                    Entry::Directory
                } else {
                    let program = file.permissions().mode() & 0o111 != 0;
                    Entry::File(fs::read(&path).expect("read it"), program)
                };
                tree.insert(path, entry);
            }
        }
        tree
    }
}

fn program(path: &Path, text: &str) {
    fs::write(path, text).expect("write a program");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("make it one");
}

/// Writes SHA256SUMS of the two programs in `place`, as a release has it.
fn sums(place: &Path) {
    let output = Command::new("/usr/bin/shasum")
        .args(["-a", "256", "caramel-oxide", "caramel-oxide-chooser"])
        .current_dir(place)
        .output()
        .expect("shasum runs");
    assert!(output.status.success(), "{}", shown(&output));
    fs::write(place.join("SHA256SUMS"), output.stdout).expect("write the sums");
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("a text")
}

fn shown(output: &Output) -> String {
    format!(
        "{:?}\n{}{}",
        output.status,
        text(&output.stdout),
        text(&output.stderr)
    )
}

fn read(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Holds that no name in `directory` is a link.
fn no_links_in(directory: &Path) {
    for entry in fs::read_dir(directory).expect("read the directory") {
        let path = entry.expect("an entry").path();
        let file = fs::symlink_metadata(&path).expect("it is there");
        assert!(!file.is_symlink(), "{} is a link", path.display());
    }
}

#[test]
fn an_empty_home_gets_caramel_oxide_itself_as_agent_kernel() {
    let home = Machine::new();
    let said = home.installs();
    let prefix = &home.prefix;
    let engine = home.places()[0].join("caramel-oxide");
    assert_eq!(read(&prefix.program()), read(&engine));
    assert_eq!(read(&prefix.engine(Engine::CaramelOxide)), read(&engine));
    assert_eq!(
        read(&prefix.share().join("caramel-oxide-chooser")),
        read(Path::new(CHOOSER))
    );
    assert_eq!(read(&prefix.release()), format!("{RELEASE}\n").as_bytes());
    for none in [
        prefix.engine(Engine::AirApparent),
        prefix.chooser(),
        prefix.repositories(),
    ] {
        assert!(!none.exists(), "{}", none.display());
    }
    let mut names: Vec<_> = fs::read_dir(prefix.path().join("share"))
        .expect("share")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    names.sort();
    assert_eq!(names, ["caramel-oxide"], "the download is gone");

    let output = home.run("agent-kernel", &home.root, &["--version"]);
    assert_eq!(text(&output.stdout), format!("{RELEASE}\n"));
    let begins = format!(
        "caramel-oxide is installed from file://{}: {RELEASE}, in ",
        home.mirror.display()
    );
    assert!(said.starts_with(&begins), "{said}");
    for line in [
        format!(
            "{} is caramel-oxide itself, in every directory.",
            prefix.program().display()
        ),
        format!("{} is on the PATH.", home.bin().display()),
        "spec-corpus is not on the PATH. It stays air-apparent's, and air-apparent's installer \
         gives it, with the Go engine:"
            .to_owned(),
        "  gh api repos/mesh-intelligence/air-apparent/contents/install.sh -H \"Accept: \
         application/vnd.github.raw\" | sh"
            .to_owned(),
        "Until mesh-intelligence/air-apparent#1098, that installer writes the Go engine over \
         agent-kernel: run caramel-oxide's install.sh again after it"
            .to_owned(),
    ] {
        assert!(said.contains(&line), "{line} in {said}");
    }
}

#[test]
fn a_home_with_the_go_engine_keeps_it_and_moves_one_repository_and_back() {
    let home = Machine::with_the_go_engine();
    let said = home.installs();
    let prefix = &home.prefix;
    let go = prefix.engine(Engine::AirApparent);
    assert_eq!(
        read(&go),
        GO_ENGINE.as_bytes(),
        "the Go engine is air-apparent"
    );
    for name in [prefix.program(), prefix.chooser()] {
        assert_eq!(read(&name), read(Path::new(CHOOSER)), "{}", name.display());
    }
    assert_eq!(read(&prefix.repositories()), b"[]\n");
    for line in [
        format!(
            "{} is the choosing program, as is {}",
            prefix.program().display(),
            prefix.chooser().display()
        ),
        format!("{} is the Go engine: {GO}.", go.display()),
        format!(
            "0 repositories are on the list, {}.",
            prefix.repositories().display()
        ),
    ] {
        assert!(said.contains(&line), "{line} in {said}");
    }

    let (one, two) = (home.repository("one"), home.repository("two"));
    let (on_go, on_rust) = ("air-apparent --profile p\n", "caramel-oxide --profile p\n");
    for place in [&one, &two] {
        assert_eq!(home.engine_in(place), on_go);
    }
    let output = home.run("caramel-oxide-chooser", &home.root, &["move", "one"]);
    assert!(output.status.success(), "{}", shown(&output));
    let moved = format!("test/one runs on {RELEASE}, which loads each of its 1 words.\n");
    assert!(
        text(&output.stdout).starts_with(&moved),
        "{}",
        shown(&output)
    );
    assert_eq!(home.engine_in(&one), on_rust);
    assert_eq!(home.engine_in(&two), on_go);

    let directory = one.to_str().expect("a text");
    let output = home.run(
        "caramel-oxide-chooser",
        &home.root,
        &["status", "--directory", directory],
    );
    assert!(output.status.success(), "{}", shown(&output));
    let status = text(&output.stdout);
    for line in [
        format!("- release: {RELEASE}\n"),
        format!("- air-apparent: {GO}\n"),
        "- on the list: test/one\n".to_owned(),
        format!(
            "- in {directory}: {RELEASE}, because the repository's origin is test/one, which is on the list\n"
        ),
    ] {
        assert!(status.contains(&line), "{line} in {status}");
    }

    // A second install keeps the list, the log, and the Go engine.
    let log = read(&prefix.log());
    let said = home.installs();
    assert!(said.contains("1 repository is on the list"), "{said}");
    assert_eq!(read(&prefix.repositories()), b"[\n  \"test/one\"\n]\n");
    assert_eq!(read(&prefix.log()), log);
    assert_eq!(read(&go), GO_ENGINE.as_bytes());
    assert_eq!(home.engine_in(&one), on_rust);

    let output = home.run("caramel-oxide-chooser", &home.root, &["back", "one"]);
    assert!(output.status.success(), "{}", shown(&output));
    assert_eq!(
        text(&output.stdout),
        "test/one runs on the Go engine again.\nOn the list: no repository.\n"
    );
    for place in [&one, &two] {
        assert_eq!(home.engine_in(place), on_go);
    }
}

#[test]
fn a_word_that_caramel_oxide_does_not_load_keeps_its_repository_on_the_go_engine() {
    let home = Machine::with_the_go_engine();
    home.installs();
    let one = home.repository("one");
    fs::write(
        one.join(".sprint-weaver/agents/x/profile.yaml"),
        "refused\n",
    )
    .expect("write it");
    let output = home.run("caramel-oxide-chooser", &home.root, &["move", "one"]);
    assert_eq!(output.status.code(), Some(1), "{}", shown(&output));
    let left = "1 of the 1 words of test/one do not load: x. ";
    assert!(text(&output.stderr).contains(left), "{}", shown(&output));
    assert_eq!(home.engine_in(&one), "air-apparent --profile p\n");
}

#[test]
fn a_canary_keeps_its_list_and_its_log_and_its_directory_goes() {
    let home = Machine::new();
    let prefix = &home.prefix;
    let canary = prefix.path().join("share/caramel-oxide-canary");
    fs::create_dir_all(&canary).expect("make the canary's directory");
    fs::create_dir_all(home.bin()).expect("make bin");
    program(&prefix.program(), CANARY);
    program(&canary.join("agent-kernel"), GO_ENGINE);
    program(
        &canary.join("caramel-oxide"),
        "#!/bin/sh\necho 'caramel-oxide version 0.1.0 (commit a)'\n",
    );
    fs::write(canary.join("canary.json"), "{}\n").expect("write the state");
    let list = "[\"test/one\"]\n";
    fs::write(canary.join("repositories.json"), list).expect("write the list");
    let log = format!("{CANARY_LINE}\n");
    fs::write(canary.join("starts.jsonl"), &log).expect("write the log");
    let go = prefix.engine(Engine::AirApparent);
    symlink("../share/caramel-oxide-canary/agent-kernel", &go).expect("the canary's link");

    let said = home.installs();
    assert!(!canary.exists(), "the canary's directory is gone");
    assert_eq!(read(&go), GO_ENGINE.as_bytes(), "a file of its own");
    assert_eq!(read(&prefix.repositories()), list.as_bytes());
    assert_eq!(read(&prefix.log()), log.as_bytes());
    for name in [prefix.program(), prefix.chooser()] {
        assert_eq!(read(&name), read(Path::new(CHOOSER)), "{}", name.display());
    }
    assert!(said.contains("1 repository is on the list"), "{said}");

    let (one, two) = (home.repository("one"), home.repository("two"));
    assert_eq!(home.engine_in(&one), "caramel-oxide --profile p\n");
    assert_eq!(home.engine_in(&two), "air-apparent --profile p\n");
    let output = home.run("caramel-oxide-chooser", &home.root, &["status"]);
    let status = text(&output.stdout);
    let table = "| a person | air-apparent | pop | 1 | 0 | 0 | 0.400 s | 0.400 s |";
    assert!(status.contains(table), "the canary's line: {status}");
}

#[test]
fn a_canary_with_a_go_engine_of_its_own_keeps_it() {
    let home = Machine::new();
    let prefix = &home.prefix;
    let canary = prefix.path().join("share/caramel-oxide-canary");
    fs::create_dir_all(&canary).expect("make the canary's directory");
    fs::create_dir_all(home.bin()).expect("make bin");
    program(&prefix.program(), CANARY);
    program(&canary.join("agent-kernel"), GO_ENGINE);
    // A person's own air-apparent, and no list: the canary's list was the trial's.
    let mine = "#!/bin/sh\necho 'agent-kernel version v0.1.0 (commit mine, built mine)'\n";
    program(&prefix.engine(Engine::AirApparent), mine);
    home.installs();
    assert_eq!(read(&prefix.engine(Engine::AirApparent)), mine.as_bytes());
    assert_eq!(
        read(&prefix.repositories()),
        b"[\"mesh-intelligence/tpm\"]\n"
    );
    assert!(!prefix.log().exists());
    assert!(!canary.exists());
}

#[test]
fn a_changed_file_stops_the_install_before_anything_is_written() {
    for with_the_go_engine in [false, true] {
        let home = if with_the_go_engine {
            Machine::with_the_go_engine()
        } else {
            Machine::new()
        };
        let before = home.tree();
        let latest = &home.places()[0];
        let changed = latest.join("caramel-oxide-chooser");
        fs::write(&changed, "another program\n").expect("change the program");
        let output = home.install(&[]);
        assert_eq!(output.status.code(), Some(1), "{}", shown(&output));
        let want = "install.sh: caramel-oxide-chooser of the latest release does not match \
                    SHA256SUMS: its SHA-256 is ";
        assert!(text(&output.stderr).starts_with(want), "{}", shown(&output));
        assert!(text(&output.stderr).ends_with("Nothing was written.\n"));
        assert_eq!(home.tree(), before, "nothing was written");

        fs::copy(CHOOSER, &changed).expect("put it back");
        let sums = fs::read_to_string(latest.join("SHA256SUMS")).expect("the sums");
        let one = sums
            .lines()
            .find(|line| line.ends_with(" caramel-oxide"))
            .expect("a line");
        fs::write(latest.join("SHA256SUMS"), format!("{one}\n")).expect("lose a line");
        let output = home.install(&[]);
        assert_eq!(output.status.code(), Some(1), "{}", shown(&output));
        let want = "install.sh: SHA256SUMS of the latest release lists no caramel-oxide-chooser, \
                    so it cannot be checked. Nothing was written.\n";
        assert_eq!(text(&output.stderr), want);
        assert_eq!(home.tree(), before, "nothing was written");
    }
}

#[test]
fn an_unknown_agent_kernel_is_refused_and_nothing_is_written() {
    let home = Machine::new();
    fs::create_dir_all(home.bin()).expect("make bin");
    let name = home.prefix.program();
    for (text_of, what) in [
        (
            "#!/bin/sh\necho 'something else 1'\n",
            "a program that prints 'something else 1' for --version",
        ),
        (
            "#!/bin/sh\nexit 1\n",
            "a program that prints nothing for --version, or does not start",
        ),
    ] {
        program(&name, text_of);
        let before = home.tree();
        let output = home.install(&[]);
        assert_eq!(output.status.code(), Some(1), "{}", shown(&output));
        let want = format!(
            "install.sh: {} is {what}, and neither caramel-oxide, the Go engine, nor a choosing \
             program, so install.sh does not know what to keep there: move it away, and run \
             install.sh again. Nothing was written.\n",
            name.display()
        );
        assert_eq!(text(&output.stderr), want);
        assert_eq!(home.tree(), before);
    }
}

#[test]
fn without_air_apparent_a_repository_off_the_list_names_both_ways_out() {
    let home = Machine::with_the_go_engine();
    home.installs();
    let (one, two) = (home.repository("one"), home.repository("two"));
    let output = home.run("caramel-oxide-chooser", &home.root, &["move", "one"]);
    assert!(output.status.success(), "{}", shown(&output));
    let go = home.prefix.engine(Engine::AirApparent);
    fs::remove_file(&go).expect("remove the Go engine");
    assert_eq!(home.engine_in(&one), "caramel-oxide --profile p\n");
    let output = home.run("agent-kernel", &two, &["--profile", "p"]);
    assert_eq!(output.status.code(), Some(125), "{}", shown(&output));
    assert_eq!(text(&output.stdout), "");
    let refused = text(&output.stderr);
    for way_out in [
        "test/two, is not on the list".to_owned(),
        format!("and this machine has none, {}", go.display()),
        "`caramel-oxide-chooser move <checkout>`".to_owned(),
        "install the Go engine with air-apparent's installer and then run caramel-oxide's \
         install.sh again"
            .to_owned(),
    ] {
        assert!(refused.contains(&way_out), "{way_out} in {refused}");
    }
    // The installer keeps the list, and says that there is no Go engine.
    let said = home.installs();
    let none = format!(
        "There is no {}, so the choosing program starts no engine",
        go.display()
    );
    assert!(said.contains(&none), "{said}");
    assert_eq!(home.engine_in(&one), "caramel-oxide --profile p\n");
}

#[test]
fn a_tag_names_the_release_and_a_wrong_command_line_is_refused() {
    let home = Machine::new();
    // Only the tag's place has the release.
    fs::remove_dir_all(home.mirror.join("latest")).expect("remove the latest");
    let output = home.install(&[]);
    assert_eq!(output.status.code(), Some(1), "{}", shown(&output));
    let want = format!(
        "install.sh: cannot download SHA256SUMS of the latest release from file://{}/latest/download/SHA256SUMS. Nothing was written.\n",
        home.mirror.display()
    );
    assert!(text(&output.stderr).ends_with(&want), "{}", shown(&output));
    assert!(!home.prefix.path().exists(), "nothing was written");
    let output = home.install(&[TAG]);
    assert!(output.status.success(), "{}", shown(&output));
    assert_eq!(
        read(&home.prefix.release()),
        format!("{RELEASE}\n").as_bytes()
    );

    for arguments in [&["--prefix"][..], &["--prefix="], &["--bogus"], &["a", "b"]] {
        let output = home.install(arguments);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{arguments:?}: {}",
            shown(&output)
        );
        assert!(
            text(&output.stderr)
                .ends_with("usage: sh install.sh [tag] [--prefix dir] [--url base]\n")
        );
    }
    let output = home.install(&["--help"]);
    assert_eq!(
        text(&output.stdout),
        "usage: sh install.sh [tag] [--prefix dir] [--url base]\n"
    );
}

#[test]
fn another_prefix_is_named_and_the_home_stays_as_it_is() {
    let home = Machine::new();
    let before = home.tree();
    let elsewhere = home.root.join("elsewhere");
    let output = home.install(&["--prefix", elsewhere.to_str().expect("a text")]);
    assert!(output.status.success(), "{}", shown(&output));
    let prefix = Prefix::new(elsewhere.clone());
    assert_eq!(read(&prefix.release()), format!("{RELEASE}\n").as_bytes());
    let not_on = format!(
        "{}/bin is not on the PATH: add it there",
        elsewhere.display()
    );
    assert!(text(&output.stdout).contains(&not_on), "{}", shown(&output));
    let mut after = home.tree();
    after.retain(|path, _| !path.starts_with(&elsewhere));
    assert_eq!(after, before, "nothing outside the prefix was written");
}

#[test]
fn another_machine_is_refused() {
    let home = Machine::new();
    let fake = home.root.join("fake");
    fs::create_dir(&fake).expect("make a directory");
    program(
        &fake.join("uname"),
        "#!/bin/sh\ncase $1 in -s) echo Linux ;; *) echo x86_64 ;; esac\n",
    );
    let mut command = Command::new("/bin/sh");
    command
        .arg(INSTALL)
        .arg(format!("--url=file://{}", home.mirror.display()));
    home.prepare(&mut command, &home.root);
    command.env("PATH", format!("{}:/usr/bin:/bin", fake.display()));
    let output = command.output().expect("the installer runs");
    assert_eq!(output.status.code(), Some(1), "{}", shown(&output));
    let want = "install.sh: caramel-oxide is released for macOS on arm64 alone, and this is Linux on x86_64\n";
    assert_eq!(text(&output.stderr), want);
    assert!(!home.prefix.path().exists());
}

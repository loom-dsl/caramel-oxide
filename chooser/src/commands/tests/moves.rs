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

//! A repository comes on the list and off it (st042-the-repositories-move,
//! st038-a-published-release R3.2).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use anyhow::Result;
use caramel_oxide_chooser::log::Chooser;
use caramel_oxide_chooser::{Engine, Repositories, choose};

use super::super::moves::{self, Done};
use super::{GO, Home, RUST, git, repository, script};

/// Loads the word of a profile that says so, when it is asked as the engine is, and
/// names itself otherwise.
pub const LOADS: &str = r#"
    [ "$1 $3 $5 $7" = "--profile --core-root --directory --validate-config" ] &&
        { [ "$4" = "$6/.sprint-weaver/agent-core" ] ||
            [ "$4" = "$6/.sdlc-manager/agent-core" ]; } && [ -d "$4" ] && grep -q '^loads$' "$2""#;

impl Home {
    /// Makes a checkout of `a/<name>` with these words, and whether each one loads.
    fn member(&self, name: &str, words: &[(&str, bool)]) -> PathBuf {
        let origin = format!("https://github.com/a/{name}.git");
        let checkout = repository(&self.path(name), &origin);
        let release = checkout.join(".sprint-weaver");
        fs::create_dir_all(release.join("agent-core")).expect("make the core root");
        for (word, loads) in words {
            let word = release.join("agents").join(word);
            fs::create_dir_all(&word).expect("make a word");
            let text = if *loads { "loads\n" } else { "does not\n" };
            fs::write(word.join("profile.yaml"), text).expect("write a profile");
        }
        checkout
    }

    fn moves<const N: usize>(&self, checkouts: [&Path; N]) -> Result<Done> {
        moves::to_caramel_oxide(&self.prefix, &checkouts.map(Path::to_owned))
    }

    fn back<const N: usize>(&self, repositories: [&Path; N]) -> Result<Done> {
        moves::back(&self.prefix, &repositories.map(Path::to_owned))
    }

    fn list(&self) -> String {
        let list = Repositories::read(&self.prefix.repositories());
        list.expect("a list").to_string()
    }

    /// The engine that a start in `directory` gets from the program.
    fn engine(&self, directory: &Path) -> Engine {
        let (engine, chooser) = choose(|_| None, directory, &self.prefix).expect("an engine");
        assert_eq!(chooser, Chooser::Repository);
        engine
    }

    /// Each file under the prefix, with its text.
    fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut files = BTreeMap::new();
        let mut open = vec![self.prefix.path().to_owned()];
        while let Some(directory) = open.pop() {
            for entry in fs::read_dir(directory).expect("read a directory") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    open.push(path);
                } else {
                    let text = fs::read(&path).expect("read the file");
                    files.insert(path, text);
                }
            }
        }
        files
    }
}

#[test]
fn a_checkout_whose_words_load_moves_and_comes_back() {
    let home = Home::new();
    let one = home.member("one", &[("pop", true), ("merge", true)]);
    let beside = home.path("one-12-a-change");
    git(&one, &["add", "."]);
    git(&one, &["commit", "--quiet", "-m", "the words"]);
    let path = beside.to_str().expect("a text");
    git(&one, &["worktree", "add", "--quiet", "--detach", path]);
    fs::create_dir_all(beside.join(".sprint-weaver/agent-core")).expect("git has no empty one");
    // The name of a directory without a profile is no word.
    fs::create_dir(one.join(".sprint-weaver/agents/units")).expect("make a directory");

    for checkout in [&one, &beside] {
        assert_eq!(home.engine(&one), Engine::AirApparent);
        let done = home.moves([checkout]).expect("it moves");
        assert!(done.left.is_empty(), "{:?}", done.left);
        let want =
            format!("a/one runs on {RUST}, which loads each of its 2 words.\nOn the list: a/one.");
        assert_eq!(done.said, want);
        for place in [&one, &beside] {
            assert_eq!(home.engine(place), Engine::CaramelOxide);
        }
        assert_eq!(home.engine(&home.checkout), Engine::AirApparent);
        let again = home.moves([checkout]).expect("it is on the list");
        assert!(
            again
                .said
                .starts_with("a/one was on the list already and runs on ")
        );

        let done = home.back([checkout]).expect("it comes back");
        assert!(done.left.is_empty(), "{:?}", done.left);
        let want = "a/one runs on the Go engine again.\nOn the list: no repository.";
        assert_eq!(done.said, want);
        assert_eq!(home.engine(&beside), Engine::AirApparent);
    }
    let files = fs::read_dir(home.prefix.share()).expect("the directory");
    assert_eq!(files.count(), 3, "the engine, the release, and the list");
}

#[test]
fn a_checkout_that_caramel_oxide_cannot_run_is_left_and_the_others_move() {
    let home = Home::new();
    let one = home.member("one", &[("pop", true)]);
    let words = [("pop", false), ("admit", true), ("check", false)];
    let old = home.member("old", &words);
    let empty = home.member("empty", &[]);
    let elsewhere = repository(&home.path("elsewhere"), "https://example.org/a/b");
    let gone = home.path("gone");
    let done = home.moves([&old, &empty, &one, &elsewhere, &gone]);
    let done = done.expect("one moves");
    assert!(done.said.starts_with("a/one runs on "), "{}", done.said);
    assert_eq!(home.list(), "a/one");
    let wants = [
        (&old, "2 of the 3 words of a/old do not load: check, pop. "),
        (&empty, "a/empty has no word in .sprint-weaver/agents"),
        (
            &elsewhere,
            "it is no checkout of a repository on github.com",
        ),
        (&gone, "it is no checkout of a repository on github.com"),
    ];
    assert_eq!(done.left.len(), wants.len(), "{:?}", done.left);
    for (left, (checkout, why)) in done.left.iter().zip(wants) {
        let want = format!("{}: {why}", checkout.display());
        assert!(left.starts_with(&want), "{left}");
    }
}

#[test]
fn nothing_moves_where_agent_kernel_is_no_choosing_program() {
    let home = Home::new();
    let one = home.member("one", &[("pop", true)]);
    let refused = |home: &Home, want: &str| {
        let before = home.files();
        let error = home.moves([&one]).err().expect("it is refused");
        let error = format!("{error:#}");
        assert!(error.contains(want), "{error}");
        assert_eq!(home.files(), before);
    };
    let program = home.prefix.program();
    let name = program.display();
    let none = "and no choosing program, so the list chooses no engine: run caramel-oxide's \
                install.sh";
    // As an installer of air-apparent leaves it, and as one of caramel-oxide does
    // where there was no engine.
    for engine in [GO, RUST] {
        script(&program, &format!("echo '{engine}'"));
        refused(&home, &format!("{name} is {engine}, {none}"));
    }
    fs::remove_file(&program).expect("remove it");
    refused(&home, &format!("{name} is missing, {none}"));

    let home = Home::new();
    fs::write(home.prefix.repositories(), "[").expect("spoil the list");
    refused(&home, "cannot read the list of the repositories, ");
    let engine = home.prefix.engine(Engine::CaramelOxide);
    fs::remove_file(&engine).expect("remove the engine");
    refused(&home, &format!("running {} --version", engine.display()));
}

#[test]
fn a_repository_comes_back_by_its_name_and_all_at_once() {
    let home = Home::new();
    let members = ["one", "two", "three"].map(|name| home.member(name, &[("pop", true)]));
    home.moves([&members[0], &members[1], &members[2]])
        .expect("they move");
    assert_eq!(home.list(), "a/one, a/three, a/two");

    fs::remove_dir_all(&members[0]).expect("lose the checkout");
    let names = ["A/One", "no/such", "nothing", "a/three"];
    let done = home.back(names.map(Path::new)).expect("two come back");
    let want = "a/one runs on the Go engine again.\n\
                no/such was not on the list.\n\
                a/three runs on the Go engine again.\n\
                On the list: a/two.";
    assert_eq!(done.said, want);
    let left = "nothing is no checkout of a repository on github.com, and no owner/name";
    assert_eq!(done.left, [left]);

    // Also with no engine to ask, and off a list that does not read.
    fs::remove_file(home.prefix.engine(Engine::CaramelOxide)).expect("remove the engine");
    for list in [None, Some("[")] {
        if let Some(text) = list {
            fs::write(home.prefix.repositories(), text).expect("spoil the list");
            let error = home.back([&members[1]]).err().expect("it does not read");
            let error = format!("{error:#}");
            assert!(error.contains("back --all") && error.contains("repositories.json"));
        }
        let done = moves::all_back(&home.prefix).expect("all come back");
        assert_eq!(done.said, "Every repository runs on the Go engine again.");
        assert_eq!(home.list(), "no repository");
        for place in [&members[1], &home.checkout] {
            assert_eq!(home.engine(place), Engine::AirApparent);
        }
    }
}

#[test]
fn without_an_install_nothing_comes_back() {
    let home = Home::new();
    fs::remove_dir_all(home.prefix.share()).expect("remove the install's directory");
    let error = moves::all_back(&home.prefix)
        .err()
        .expect("there is no list");
    let want = format!(
        "there is no install of caramel-oxide at {}",
        home.prefix.share().display()
    );
    assert_eq!(format!("{error:#}").split(':').next(), Some(&*want));
}

#[test]
fn a_start_beside_a_move_reads_a_whole_list() {
    let home = Home::new();
    let members = ["one", "two"].map(|name| home.member(name, &[("pop", true)]));
    let path = home.prefix.repositories();
    let done = AtomicBool::new(false);
    thread::scope(|scope| {
        let starts = scope.spawn(|| {
            let mut lists = Vec::new();
            while !done.load(Ordering::Relaxed) {
                // As the program reads it at each start.
                lists.push(Repositories::read(&path).map(|list| list.to_string()));
            }
            lists
        });
        // Two commands at a time, of which neither undoes what the other does.
        let commands = members.each_ref().map(|member| {
            let home = &home;
            scope.spawn(move || {
                for _ in 0..20 {
                    home.moves([member]).expect("it moves");
                    assert_eq!(home.engine(member), Engine::CaramelOxide);
                    home.back([member]).expect("it comes back");
                    assert_eq!(home.engine(member), Engine::AirApparent);
                }
            })
        });
        let commands = commands.map(thread::ScopedJoinHandle::join);
        done.store(true, Ordering::Relaxed);
        for list in starts.join().expect("the starts") {
            let list = list.expect("a whole list");
            let lists = ["no repository", "a/one", "a/two", "a/one, a/two"];
            assert!(lists.contains(&list.as_str()), "{list}");
        }
        assert!(commands.iter().all(Result::is_ok), "{commands:?}");
    });
    assert_eq!(home.list(), "no repository");
}

#[test]
fn a_checkout_that_keeps_the_old_name_of_the_release_still_moves() {
    let home = Home::new();
    let one = home.member("one", &[("pop", true)]);
    fs::rename(one.join(".sprint-weaver"), one.join(".sdlc-manager")).expect("rename");
    fs::create_dir_all(one.join(".sdlc-manager/agent-core")).expect("keep the core root");
    let done = home.moves([&one]).expect("it moves");
    assert!(done.left.is_empty(), "{:?}", done.left);
    assert!(done.said.contains("which loads each of its 1 words"));
}

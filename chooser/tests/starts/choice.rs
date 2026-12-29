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

//! Which engine a start is on, and what it starts
//! (st030-tpm-starts-the-rust-engine R1.1, R1.2, R1.5, st042-the-repositories-move,
//! st038-a-published-release R2.3).

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;

use caramel_oxide_chooser::log::{Chooser, Exit};
use caramel_oxide_chooser::{Engine, INHERITED, INHERITED_BEFORE, NAMED};

use super::home::{ANOTHER, CHOOSER, Home, SAYS_ITS_NAME, TPM, facts, git, run, text};

const DONE: Exit = Exit::Status(0);

/// Says which engine it is and, when it is started with a directory, starts a child
/// there as a word's script does, by the name alone.
const STARTS_A_CHILD: &str = r#"
echo "${0##*/} $AGENT_KERNEL_ENGINE."
case $1 in /*) cd "$1" && agent-kernel --profile child/profile.yaml ;; esac
"#;

fn starts_on(home: &Home, command: &mut Command, engine: Engine) {
    let output = run(command);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(text(&output.stderr), "");
    let name = format!("{engine}\n");
    assert_eq!(text(&output.stdout), name, "{:?}", home.starts().last());
}

#[test]
fn the_engine_is_the_one_of_the_repository() {
    use Engine::{AirApparent, CaramelOxide};

    let home = Home::new(SAYS_ITS_NAME);
    let tpm = home.repository("tpm", TPM);
    let beside = home.path("tpm-12-a-change");
    let inside = home.path("tpm/.claude/worktrees/a-chat");
    for worktree in [&beside, &inside] {
        let worktree = worktree.to_str().expect("a text");
        git(&tpm, ["worktree", "add", "--quiet", "--detach", worktree]);
    }
    let places = [
        (tpm.clone(), CaramelOxide),
        (home.directory("tpm/docs/specs"), CaramelOxide),
        (beside, CaramelOxide),
        (inside, CaramelOxide),
        (home.repository("tpm-reports", ANOTHER), AirApparent),
        (home.repository("tpm/inner", ANOTHER), AirApparent),
        (home.directory("nowhere"), AirApparent),
    ];
    for (place, engine) in &places {
        let mut command = home.command(place);
        starts_on(
            &home,
            command.args(["--profile", "a/profile.yaml"]),
            *engine,
        );
        let last = home.starts().pop().expect("a start");
        assert_eq!(facts(&last), (*engine, Chooser::Repository, DONE));
        assert_eq!(Path::new(&last.begun.directory), place);
        let profile = last.begun.profile.expect("the profile");
        assert_eq!(Path::new(&profile), place.join("a/profile.yaml"));
    }
    assert_eq!(home.starts().len(), places.len());
}

#[test]
fn the_list_is_read_at_each_start() {
    use Engine::{AirApparent, CaramelOxide};

    let home = Home::new(SAYS_ITS_NAME);
    let places = [
        home.repository("tpm", TPM),
        home.repository("tpm-reports", ANOTHER),
        home.repository("elsewhere", "https://example.org/mesh-intelligence/tpm"),
        home.directory("nowhere"),
    ];
    for (list, on_caramel_oxide) in [
        (
            Some(r#"["mesh-intelligence/tpm"]"#),
            [true, false, false, false],
        ),
        (
            Some(r#"["mesh-intelligence/tpm-reports"]"#),
            [false, true, false, false],
        ),
        (
            Some(r#"["mesh-intelligence/tpm", "Mesh-Intelligence/TPM-Reports"]"#),
            [true, true, false, false],
        ),
        (Some("[]"), [false; 4]),
        // No list is an empty one: the trial's default went with the canary.
        (None, [false; 4]),
    ] {
        match list {
            Some(list) => fs::write(home.prefix.repositories(), list).expect("write the list"),
            None => fs::remove_file(home.prefix.repositories()).expect("remove the list"),
        }
        for (place, is_on_it) in places.iter().zip(on_caramel_oxide) {
            let engine = if is_on_it { CaramelOxide } else { AirApparent };
            starts_on(&home, &mut home.command(place), engine);
        }
    }
}

#[test]
fn a_word_over_another_directory_is_on_the_engine_of_that_one() {
    let home = Home::new(SAYS_ITS_NAME);
    let tpm = home.repository("tpm", TPM);
    let another = home.repository("another", ANOTHER);
    for (from, over, engine) in [
        (&tpm, "../another", Engine::AirApparent),
        (&another, "../tpm", Engine::CaramelOxide),
        (&another, "../gone", Engine::AirApparent),
        (&tpm, ".", Engine::CaramelOxide),
        (&tpm, "", Engine::CaramelOxide),
    ] {
        let mut command = home.command(from);
        starts_on(&home, command.args(["--directory", over]), engine);
        let last = home.starts().pop().expect("a start");
        let place = Path::new(&last.begun.directory);
        assert!(place.is_absolute(), "{}", place.display());
        assert_eq!(last.begun.profile, None);
        assert_eq!(facts(&last).1, Chooser::Repository);
        assert!(over.len() < 2 && place == from || place.ends_with(over));
    }
}

#[test]
fn a_hook_of_another_repository_does_not_change_the_engine() {
    let home = Home::new(SAYS_ITS_NAME);
    let tpm = home.repository("tpm", TPM);
    let another = home.repository("another", ANOTHER);
    let mut command = home.command(&tpm);
    command.env("GIT_DIR", another.join(".git"));
    starts_on(&home, &mut command, Engine::CaramelOxide);
}

#[test]
fn what_a_word_starts_is_on_the_words_engine() {
    let home = Home::new(STARTS_A_CHILD);
    let nowhere = home.directory("nowhere");
    let tpm = home.repository("tpm", TPM);
    let another = home.repository("another", ANOTHER);
    for (place, child, engine) in [
        (&tpm, &nowhere, Engine::CaramelOxide),
        (&tpm, &another, Engine::CaramelOxide),
        (&another, &tpm, Engine::AirApparent),
    ] {
        let before = home.starts().len();
        let output = run(home.command(place).arg(child));
        let both = format!("{engine} .\n{engine} .\n");
        assert_eq!(text(&output.stdout), both);
        let starts = home.starts().split_off(before);
        // The child ends first.
        let facts: Vec<_> = starts.iter().map(facts).collect();
        let want = [Chooser::Word, Chooser::Repository].map(|chooser| (engine, chooser, DONE));
        assert_eq!(facts, want);
        assert_eq!(Path::new(&starts[0].begun.directory), child);
        assert_eq!(Path::new(&starts[1].begun.directory), place);
    }
}

#[test]
fn a_person_names_the_engine_of_one_start_and_of_what_it_starts() {
    let home = Home::new(STARTS_A_CHILD);
    let nowhere = home.directory("nowhere");
    let tpm = home.repository("tpm", TPM);
    for (place, engine) in [
        (&tpm, Engine::AirApparent),
        (&tpm, Engine::CaramelOxide),
        (&nowhere, Engine::CaramelOxide),
    ] {
        let before = home.starts().len();
        let mut command = home.command(place);
        // It counts before the engine of a word too.
        command.env(INHERITED, "caramel-oxide");
        let output = run(command.env(NAMED, engine.name()).arg(&nowhere));
        let both = format!("{engine} .\n{engine} .\n");
        assert_eq!(text(&output.stdout), both, "no child sees {NAMED}");
        let facts: Vec<_> = home.starts()[before..].iter().map(facts).collect();
        let want = [Chooser::Word, Chooser::Person].map(|chooser| (engine, chooser, DONE));
        assert_eq!(facts, want);
    }
    let mut command = home.command(&tpm);
    let output = run(command.env(NAMED, ""));
    assert_eq!(text(&output.stdout), "caramel-oxide .\n", "it names none");
    // The Go engine's name from before names it still.
    let mut command = home.command(&tpm);
    let output = run(command.env(NAMED, "agent-kernel").arg(&nowhere));
    let both = "air-apparent .\nair-apparent .\n";
    assert_eq!(text(&output.stdout), both);
}

#[test]
fn a_word_that_the_canary_started_hands_its_engine_on() {
    // Says which variables it got, and starts a child as STARTS_A_CHILD does.
    let script = r#"
echo "${0##*/} ${CARAMEL_OXIDE_CHOOSER_ENGINE:-none} ${CARAMEL_OXIDE_CANARY_ENGINE:-none}"
case $1 in /*) cd "$1" && agent-kernel --profile child/profile.yaml ;; esac
"#;
    let home = Home::new(script);
    let nowhere = home.directory("nowhere");
    let tpm = home.repository("tpm", TPM);
    for (before, engine) in [
        ("caramel-oxide", Engine::CaramelOxide),
        ("agent-kernel", Engine::AirApparent),
    ] {
        let mut command = home.command(&tpm);
        let output = run(command.env(INHERITED_BEFORE, before).arg(&nowhere));
        let both = format!("{engine} {engine} none\n{engine} {engine} none\n");
        assert_eq!(text(&output.stdout), both, "{before}");
        let last = home.starts().pop().expect("a start");
        assert_eq!(facts(&last), (engine, Chooser::Word, DONE));
    }
}

#[test]
fn a_name_of_no_engine_is_refused() {
    let home = Home::new(SAYS_ITS_NAME);
    let tpm = home.repository("tpm", TPM);
    for variable in [NAMED, INHERITED, INHERITED_BEFORE] {
        let output = run(home.command(&tpm).env(variable, "caramel"));
        assert_eq!(output.status.code(), Some(125));
        assert_eq!(text(&output.stdout), "", "no engine ran");
        let want = format!(
            "{CHOOSER}{variable} is `caramel`, and an engine is caramel-oxide or air-apparent, \
             which agent-kernel names too\n"
        );
        assert_eq!(text(&output.stderr), want);
    }
    assert_eq!(home.starts(), []);
}

#[test]
fn the_files_are_found_from_the_programs_own_place() {
    let home = Home::new(SAYS_ITS_NAME);
    let link = home.directory("elsewhere").join("ak");
    symlink(home.prefix.program(), &link).expect("link to the program");
    let mut command = Command::new(&link);
    command.env_clear().current_dir(home.repository("tpm", TPM));
    starts_on(&home, &mut command, Engine::CaramelOxide);
    assert_eq!(facts(&home.only_start()).1, Chooser::Repository);
}

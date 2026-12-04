// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! What a start does when a file of the canary is not as it should be.

use std::fs;

use canary::log::{Chooser, Exit};
use canary::{Engine, INHERITED, NAMED, is_program};

use super::home::{CANARY, Home, SAYS_ITS_NAME, TPM, facts, run, text};

#[test]
fn an_engine_that_is_missing_is_a_failure_and_never_the_other_one() {
    for engine in Engine::ALL {
        let home = Home::new(SAYS_ITS_NAME);
        let program = home.prefix.engine(engine);
        fs::remove_file(&program).expect("remove the engine");
        let mut command = home.command(&home.repository("tpm", TPM));
        let output = run(command.env(NAMED, engine.name()));
        assert_eq!(output.status.code(), Some(125));
        assert_eq!(text(&output.stdout), "", "no engine ran");
        let said = text(&output.stderr);
        let want = format!("{CANARY}cannot start {engine}, {}: ", program.display());
        assert!(said.starts_with(&want) && said.ends_with(")\n"), "{said}");
        let want = (engine, Chooser::Person, Exit::Status(125));
        assert_eq!(facts(&home.only_start()), want);
    }
}

#[test]
fn a_log_that_cannot_be_written_leaves_the_result_as_it_is() {
    let home = Home::new("echo the report; echo the last line >&2; exit 2");
    let log = home.prefix.log();
    fs::create_dir(&log).expect("make a directory in its place");
    let output = run(&mut home.command(&home.path("")));
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(text(&output.stdout), "the report\n");
    let lines: Vec<&str> = text(&output.stderr).lines().collect();
    let want = format!("{CANARY}cannot write the log {}: ", log.display());
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0] == "the last line" && lines[1].starts_with(&want),
        "{lines:?}"
    );
}

#[test]
fn a_state_that_cannot_be_read_leaves_the_result_as_it_is() {
    let home = Home::new(SAYS_ITS_NAME);
    let state = home.prefix.state();
    fs::write(&state, "{}").expect("write another state");
    let output = run(&mut home.command(&home.repository("tpm", TPM)));
    assert!(output.status.success());
    assert_eq!(text(&output.stdout), "caramel-oxide\n");
    let said = text(&output.stderr);
    let want = format!(
        "{CANARY}cannot read the engines' versions, {}: ",
        state.display()
    );
    assert!(
        said.starts_with(&want) && said.lines().count() == 1,
        "{said}"
    );
    let start = home.only_start();
    assert_eq!(start.begun.version, None);
    assert_eq!(start.begun.engine, Engine::CaramelOxide);
}

#[test]
fn a_list_that_does_not_read_starts_neither_engine() {
    let home = Home::new(SAYS_ITS_NAME);
    let tpm = home.repository("tpm", TPM);
    let list = home.prefix.repositories();
    let want = format!(
        "{CANARY}cannot read the list of the repositories, {}: ",
        list.display()
    );
    for spoilt in ["", "[\"mesh-intelligence/tpm\"", "[\"tpm\"]", "{}"] {
        fs::write(&list, spoilt).expect("spoil the list");
        for place in [&tpm, &home.path("")] {
            let output = run(&mut home.command(place));
            assert_eq!(output.status.code(), Some(125), "{spoilt}");
            assert_eq!(text(&output.stdout), "", "no engine ran");
            let said = text(&output.stderr);
            assert!(said.starts_with(&want), "{said}");
        }
    }
    assert_eq!(home.starts(), []);
    // A word that runs goes on to its end, and a person has a way out.
    for variable in [NAMED, INHERITED] {
        let output = run(home.command(&tpm).env(variable, "agent-kernel"));
        assert_eq!(text(&output.stdout), "agent-kernel\n");
    }
}

#[test]
fn the_program_is_told_from_what_it_starts() {
    let home = Home::new(SAYS_ITS_NAME);
    assert!(is_program(&home.prefix.program()).expect("it is there"));
    for engine in Engine::ALL {
        assert!(!is_program(&home.prefix.engine(engine)).expect("it is there"));
    }
    assert_eq!(home.starts(), [], "and nothing is started for it");
}

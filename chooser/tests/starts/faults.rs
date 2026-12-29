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

//! What a start does when a file of the install is not as it should be
//! (st038-a-published-release R2.3).

use std::fs;
use std::process::Command;

use caramel_oxide_chooser::log::{Chooser, Exit};
use caramel_oxide_chooser::{Engine, INHERITED, NAMED, is_program};

use super::home::{ANOTHER, CHOOSER, Home, SAYS_ITS_NAME, TPM, facts, run, text};

#[test]
fn an_engine_that_does_not_start_is_a_failure_and_never_the_other_one() {
    let home = Home::new(SAYS_ITS_NAME);
    let program = home.prefix.engine(Engine::CaramelOxide);
    fs::remove_file(&program).expect("remove the engine");
    let output = run(&mut home.command(&home.repository("tpm", TPM)));
    assert_eq!(output.status.code(), Some(125));
    assert_eq!(text(&output.stdout), "", "no engine ran");
    let said = text(&output.stderr);
    let want = format!(
        "{CHOOSER}cannot start caramel-oxide, {}: ",
        program.display()
    );
    assert!(said.starts_with(&want) && said.ends_with(")\n"), "{said}");
    let want = (Engine::CaramelOxide, Chooser::Repository, Exit::Status(125));
    assert_eq!(facts(&home.only_start()), want);
}

#[test]
fn without_the_go_engine_a_repository_off_the_list_is_refused_with_both_ways_out() {
    let home = Home::new(SAYS_ITS_NAME);
    let tpm = home.repository("tpm", TPM);
    let another = home.repository("tpm-reports", ANOTHER);
    let go = home.prefix.engine(Engine::AirApparent);
    fs::remove_file(&go).expect("remove the Go engine");
    let mut command = home.command(&tpm);
    let output = run(&mut command);
    assert_eq!(text(&output.stdout), "caramel-oxide\n", "it is on the list");
    for (place, variable, why) in [
        (
            &another,
            None,
            format!(
                "the repository of {}, mesh-intelligence/tpm-reports, is not on the list",
                another.display()
            ),
        ),
        (
            &home.path(""),
            None,
            "is in no repository whose origin is on github.com".to_owned(),
        ),
        (
            &tpm,
            Some("air-apparent"),
            format!("{NAMED} names the Go engine"),
        ),
    ] {
        let mut command = home.command(place);
        if let Some(value) = variable {
            command.env(NAMED, value);
        }
        let output = run(&mut command);
        assert_eq!(output.status.code(), Some(125), "{output:?}");
        assert_eq!(text(&output.stdout), "", "no engine ran");
        let said = text(&output.stderr);
        assert!(said.starts_with(CHOOSER) && said.contains(&why), "{said}");
        let both = format!(
            "and this machine has none, {}: move the repository onto the list with \
             `caramel-oxide-chooser move <checkout>`, or install the Go engine with \
             air-apparent's installer and then run caramel-oxide's install.sh again",
            go.display()
        );
        assert!(said.contains(&both), "{said}");
        assert_eq!(said.lines().count(), 1, "{said}");
    }
    assert_eq!(home.starts().len(), 1, "a start that is refused is none");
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
    let want = format!("{CHOOSER}cannot write the log {}: ", log.display());
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0] == "the last line" && lines[1].starts_with(&want),
        "{lines:?}"
    );
}

#[test]
fn a_release_that_cannot_be_read_leaves_the_result_as_it_is() {
    let home = Home::new(SAYS_ITS_NAME);
    let release = home.prefix.release();
    fs::remove_file(&release).expect("remove the release");
    let tpm = home.repository("tpm", TPM);
    let output = run(&mut home.command(&tpm));
    assert_eq!(
        (text(&output.stdout), text(&output.stderr)),
        ("caramel-oxide\n", "")
    );
    assert_eq!(home.starts().pop().expect("a start").begun.version, None);

    fs::create_dir(&release).expect("make a directory in its place");
    let output = run(&mut home.command(&tpm));
    assert!(output.status.success());
    assert_eq!(text(&output.stdout), "caramel-oxide\n");
    let said = text(&output.stderr);
    let want = format!("{CHOOSER}cannot read the release, {}: ", release.display());
    assert!(
        said.starts_with(&want) && said.lines().count() == 1,
        "{said}"
    );
    let start = home.starts().pop().expect("a start");
    assert_eq!(start.begun.version, None);
    assert_eq!(start.begun.engine, Engine::CaramelOxide);
}

#[test]
fn a_list_that_does_not_read_starts_neither_engine() {
    let home = Home::new(SAYS_ITS_NAME);
    let tpm = home.repository("tpm", TPM);
    let list = home.prefix.repositories();
    let want = format!(
        "{CHOOSER}cannot read the list of the repositories, {}: ",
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
        let output = run(home.command(&tpm).env(variable, "air-apparent"));
        assert_eq!(text(&output.stdout), "air-apparent\n");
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

#[test]
fn a_copy_of_the_program_in_the_go_engines_place_is_never_started() {
    let home = Home::new(SAYS_ITS_NAME);
    let go = home.prefix.engine(Engine::AirApparent);
    fs::copy(home.prefix.program(), &go).expect("copy the program there");
    let output = run(&mut home.command(&home.path("")));
    assert_eq!(output.status.code(), Some(125));
    assert_eq!(text(&output.stdout), "", "no engine ran");
    let want = format!(
        "{CHOOSER}{} is this choosing program itself, and no engine, so it starts nothing: ",
        go.display()
    );
    assert!(text(&output.stderr).starts_with(&want), "{output:?}");
    assert_eq!(home.starts(), []);

    // Started by that name, as another build of it would be, it starts nothing
    // either.
    let mut command = Command::new(&go);
    home.prepare(&mut command, &home.path(""));
    let output = run(&mut command);
    assert_eq!(output.status.code(), Some(125));
    assert_eq!(text(&output.stdout), "", "no engine ran");
    let want = format!(
        "{CHOOSER}this program stands under the name of the engine air-apparent, and starts \
         nothing: "
    );
    assert!(text(&output.stderr).starts_with(&want), "{output:?}");
    assert_eq!(home.starts(), []);
}

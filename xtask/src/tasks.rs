// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The composite gates: one release's tests, and the full CI run.

use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::ReleaseId;
use crate::audit;

/// One named step of a composite gate.
type Stage<'a> = (&'a str, Box<dyn FnOnce() -> Result<()> + 'a>);

/// Runs the use-case integration tests for one release.
///
/// # Errors
///
/// Returns an error when the release has no integration test directory, or
/// when cargo reports a test failure.
pub fn test_release(rel: ReleaseId) -> Result<()> {
    let target = rel.target_name();
    let dir = audit::workspace_root().join("tests").join(&target);
    if !dir.is_dir() {
        bail!(
            "release {rel} has no integration tests: expected a directory at tests/{target}/ \
             holding a main.rs and one file per use case, which the release that implements \
             {rel} creates"
        );
    }
    cargo(&["test", "--test", &target])
}

/// Runs the full gate: formatting, lints, tests, then the specification audit.
///
/// # Errors
///
/// Returns an error naming the first stage that failed. Later stages do not
/// run, so the reported failure is the one to fix first.
pub fn ci() -> Result<()> {
    run_stages(vec![
        ("fmt", Box::new(|| cargo(&["fmt", "--check"]))),
        (
            "clippy",
            Box::new(|| cargo(&["clippy", "--all-targets", "--", "-D", "warnings"])),
        ),
        ("test", Box::new(|| cargo(&["test"]))),
        ("audit", Box::new(audit::run)),
    ])
}

/// Runs stages in order, stopping at the first failure.
fn run_stages(stages: Vec<Stage<'_>>) -> Result<()> {
    for (name, run) in stages {
        println!("ci: {name}");
        run().with_context(|| format!("ci stage {name} failed"))?;
    }
    println!("ci: all stages passed");
    Ok(())
}

/// Runs cargo with the given arguments, streaming its output through.
///
/// Output is inherited rather than captured, so a long clippy or test run
/// shows progress as it happens.
fn cargo(args: &[&str]) -> Result<()> {
    run("cargo", args)
}

/// Spawns a command and waits for it, mapping failure to an error.
///
/// # Errors
///
/// Returns an error naming the program when it cannot be spawned, and one
/// naming the command and exit code when it runs but fails.
fn run(program: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .status()
        .with_context(|| format!("running {program}: is it on PATH?"))?;

    if !status.success() {
        let rendered = format!("{program} {}", args.join(" "));
        match status.code() {
            Some(code) => bail!("{rendered} exited with code {code}"),
            None => bail!("{rendered} was terminated by a signal"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::fs;

    #[test]
    fn stages_run_in_order_when_all_pass() {
        let ran = RefCell::new(Vec::new());
        let stages: Vec<Stage<'_>> = vec![
            (
                "first",
                Box::new(|| {
                    ran.borrow_mut().push("first");
                    Ok(())
                }),
            ),
            (
                "second",
                Box::new(|| {
                    ran.borrow_mut().push("second");
                    Ok(())
                }),
            ),
        ];

        run_stages(stages).expect("all stages pass");
        assert_eq!(*ran.borrow(), ["first", "second"]);
    }

    #[test]
    fn a_failing_stage_stops_the_rest() {
        let ran = RefCell::new(Vec::new());
        let stages: Vec<Stage<'_>> = vec![
            (
                "first",
                Box::new(|| {
                    ran.borrow_mut().push("first");
                    Ok(())
                }),
            ),
            (
                "second",
                Box::new(|| {
                    ran.borrow_mut().push("second");
                    bail!("deliberate failure")
                }),
            ),
            (
                "third",
                Box::new(|| {
                    ran.borrow_mut().push("third");
                    Ok(())
                }),
            ),
        ];

        let err = run_stages(stages).expect_err("the second stage fails");
        assert!(
            err.to_string().contains("ci stage second failed"),
            "the error names the failing stage: {err}"
        );
        assert_eq!(
            *ran.borrow(),
            ["first", "second"],
            "the third stage must not run"
        );
    }

    #[test]
    fn a_missing_program_names_itself() {
        let err = run("definitely-not-a-real-program-xyz", &[])
            .expect_err("a missing program must not spawn");
        assert!(
            err.to_string()
                .contains("definitely-not-a-real-program-xyz"),
            "the error names the program: {err}"
        );
    }

    #[test]
    fn a_nonzero_exit_reports_the_code() {
        let err = run("false", &[]).expect_err("false always exits nonzero");
        assert!(
            err.to_string().contains("exited with code 1"),
            "the error names the exit code: {err}"
        );
    }

    #[test]
    fn test_release_reports_a_missing_directory() {
        let rel: ReleaseId = "00.0".parse().expect("well-formed release");
        let err = test_release(rel).expect_err("no release is implemented");
        let message = err.to_string();
        assert!(message.contains("00.0"), "names the release: {message}");
        assert!(
            message.contains("tests/rel00_0/"),
            "names the expected directory: {message}"
        );
    }

    /// The audit stage fails when the docs tree it reads has a defect.
    ///
    /// Exercises the same function `ci` calls, against a fixture tree carrying
    /// one untraced requirement item.
    #[test]
    fn the_audit_stage_fails_on_a_broken_docs_tree() {
        let docs = audit::workspace_root().join("target/ci-fixtures/broken");
        let _ = fs::remove_dir_all(&docs);
        for dir in ["software-requirements", "use-cases", "test-suites"] {
            fs::create_dir_all(docs.join("specs").join(dir)).expect("create fixture dir");
        }
        fs::create_dir_all(docs.join("interfaces")).expect("create interfaces dir");
        fs::write(docs.join("ARCHITECTURE.yaml"), "interfaces: []\n").expect("write architecture");
        fs::write(
            docs.join("road-map.yaml"),
            "id: r\ntitle: t\nreleases: []\n",
        )
        .expect("write roadmap");
        fs::write(
            docs.join("SPECIFICATIONS.yaml"),
            "id: s\ntitle: t\noverview: o\nroadmap_summary: []\nsrd_index: []\n\
             use_case_index: []\ntest_suite_index: []\nsrd_to_use_case_mapping: []\n\
             coverage_gaps: none\n",
        )
        .expect("write specifications");
        fs::write(
            docs.join("specs/software-requirements/srd001-untraced.yaml"),
            "id: srd001-untraced\ntitle: t\nproblem: |\n  none\ngoals:\n  - G1: none\n\
             requirements:\n  R1:\n    title: g\n    items:\n      - \"R1.1\": untraced\n\
             non_goals:\n  - none\nacceptance_criteria: []\n",
        )
        .expect("write srd");

        let err = audit::run_at(&docs).expect_err("an untraced requirement is a finding");
        assert!(
            err.to_string().contains("audit found"),
            "the audit reports its findings: {err}"
        );

        let _ = fs::remove_dir_all(&docs);
    }
}

// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The composite gates: one release's tests, and the full CI run.

use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::ReleaseId;
use crate::vendor;

/// The core crate, which performs no I/O and so builds for wasm32.
const CORE_CRATE: &str = "caramel-oxide";

/// The target the core must build for with no host at all (srd018 R5.2).
const WASM_TARGET: &str = "wasm32-unknown-unknown";

/// The crate whose tests call the core's checker from a wasm32 build
/// (st008 R1.3).
const SMOKE_CRATE: &str = "caramel-oxide-wasm-smoke";

/// The wasm32 target the smoke test builds for: the core's code is the same
/// as on wasm32-unknown-unknown, and WASI gives the test harness a way to
/// report.
const SMOKE_TARGET: &str = "wasm32-wasip1";

/// The runtime .cargo/config.toml names as the smoke target's runner.
const SMOKE_RUNNER: &str = "wasmtime";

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
    let dir = crate::workspace_root().join("tests").join(&target);
    if !dir.is_dir() {
        bail!(
            "release {rel} has no integration tests: expected a directory at tests/{target}/ \
             holding a main.rs and one file per use case, which the release that implements \
             {rel} creates"
        );
    }
    cargo(&["test", "--test", &target])
}

/// Runs the full gate: formatting, lints, the vendored specification against
/// its pin, tests, the core's wasm32 build, the wasm32 smoke test, then
/// advisories. The corpus under docs/ is gated by sdlc-manager's check, so
/// no stage reads it (GH-141).
///
/// The pin check runs before the tests, which read the vendored copy, so a
/// drifted copy is reported as drift rather than as a failing snapshot.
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
        ("spec-pin", Box::new(vendor::check_pin)),
        ("test", Box::new(|| cargo(&["test"]))),
        (
            "wasm32",
            Box::new(|| cargo(&["build", "--package", CORE_CRATE, "--target", WASM_TARGET])),
        ),
        ("wasm32-smoke", Box::new(wasm32_smoke)),
        ("advisories", Box::new(advisories)),
    ])
}

/// Runs the wasm32 smoke test: the smoke crate's tests built for
/// wasm32-wasip1 and run under wasmtime (st008 R1.3).
///
/// # Errors
///
/// Returns an error when wasmtime is not installed, naming how to install it:
/// the stage fails rather than skips, since a gate that passes without
/// running the test would claim what it never checked. Returns cargo's error
/// when a test fails.
pub fn wasm32_smoke() -> Result<()> {
    wasm32_smoke_with(SMOKE_RUNNER)
}

/// As [`wasm32_smoke`], with the runner injected so tests substitute a
/// missing one.
fn wasm32_smoke_with(runner: &str) -> Result<()> {
    match Command::new(runner).arg("--version").output() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => bail!(
            "{runner} is not installed, and the wasm32 smoke test runs on it: install it \
             (curl https://wasmtime.dev/install.sh -sSf | bash, or brew install wasmtime) \
             and put it on PATH"
        ),
        Err(source) => Err(source).with_context(|| format!("running {runner} --version")),
        Ok(output) if !output.status.success() => bail!("{runner} --version failed"),
        Ok(_) => cargo(&["test", "--package", SMOKE_CRATE, "--target", SMOKE_TARGET]),
    }
}

/// Checks the dependency tree against the `RustSec` advisory database.
///
/// # Errors
///
/// Returns an error when cargo-audit runs and reports an applicable advisory,
/// or fails for any reason other than not being installed — a fetch failure
/// fails the stage honestly rather than pretending to have checked. A machine
/// without the tool skips with a printed notice and a passing stage, so the
/// gate stays green for developers who have not installed it.
pub fn advisories() -> Result<()> {
    advisories_with("cargo-audit")
}

/// As [`advisories`], with the program injected so tests substitute a fake.
fn advisories_with(program: &str) -> Result<()> {
    match Command::new(program).arg("audit").status() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            println!(
                "advisories: skipped — {program} is not installed \
                 (cargo install cargo-audit to enable the gate)"
            );
            Ok(())
        }
        Err(source) => Err(source).with_context(|| format!("running {program}")),
        Ok(status) if status.success() => Ok(()),
        Ok(status) => match status.code() {
            Some(code) => bail!("{program} audit exited with code {code}"),
            None => bail!("{program} audit was terminated by a signal"),
        },
    }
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

    /// Writes an executable script and returns its path, for faking cargo-audit.
    #[cfg(unix)]
    fn fake_tool(name: &str, exit_code: i32) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let dir = crate::workspace_root().join("target/advisory-fixtures");
        fs::create_dir_all(&dir).expect("create fixture dir");
        let path = dir.join(name);
        fs::write(&path, format!("#!/bin/sh\nexit {exit_code}\n")).expect("write script");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod");
        path
    }

    #[test]
    fn advisories_skip_when_the_tool_is_absent() {
        advisories_with("definitely-not-cargo-audit-xyz")
            .expect("a missing tool skips the stage rather than failing it");
    }

    #[cfg(unix)]
    #[test]
    fn advisories_pass_when_the_tool_reports_clean() {
        let tool = fake_tool("fake-audit-clean", 0);
        advisories_with(tool.to_str().expect("utf-8 path"))
            .expect("a clean advisory run passes the stage");
    }

    #[cfg(unix)]
    #[test]
    fn advisories_fail_when_the_tool_reports_findings() {
        let tool = fake_tool("fake-audit-dirty", 1);
        let err = advisories_with(tool.to_str().expect("utf-8 path"))
            .expect_err("an applicable advisory fails the stage");
        assert!(
            err.to_string().contains("exited with code 1"),
            "the error carries the exit code: {err}"
        );
    }

    /// The crates of the advisories that `.cargo/audit.toml` sets aside, which
    /// the program that gets a credential must not have
    /// (st029-writes-to-the-real-github R1.5).
    const SET_ASIDE: [(&str, &str); 1] = [("RUSTSEC-2024-0449", "unsafe-libyaml")];

    #[test]
    fn an_advisory_is_set_aside_only_for_a_crate_that_the_engine_lacks() {
        let root = crate::workspace_root();
        let settings = fs::read_to_string(root.join(".cargo/audit.toml")).expect("the settings");
        let ignored: Vec<&str> = settings
            .lines()
            .filter(|line| !line.trim_start().starts_with('#'))
            .flat_map(|line| line.split('"'))
            .filter(|text| text.starts_with("RUSTSEC-"))
            .collect();
        assert_eq!(ignored, SET_ASIDE.map(|(advisory, _)| advisory));

        let tree = |package: &str| {
            let output = Command::new(env!("CARGO"))
                .args(["tree", "--locked", "--target", "all", "--prefix", "none"])
                .args(["--edges", "normal,build", "--package", package])
                .current_dir(&root)
                .output()
                .expect("cargo tree starts");
            assert!(output.status.success(), "{output:?}");
            String::from_utf8(output.stdout).expect("cargo tree writes UTF-8")
        };
        let has = |tree: &str, name: &str| {
            tree.lines()
                .any(|line| line.split(' ').next() == Some(name))
        };
        let (engine, tasks) = (tree("caramel-oxide-cli"), tree("xtask"));
        assert!(has(&engine, "caramel-oxide-host"), "{engine}");
        for (advisory, name) in SET_ASIDE {
            assert!(!has(&engine, name), "{advisory} holds for the engine");
            assert!(has(&tasks, name), "{advisory} need not be set aside");
        }
    }

    #[test]
    fn the_wasm32_smoke_stage_fails_when_its_runner_is_absent() {
        let err = wasm32_smoke_with("definitely-not-wasmtime-xyz")
            .expect_err("a missing runner fails the stage rather than skipping it");
        let message = err.to_string();
        assert!(message.contains("is not installed"), "{message}");
        assert!(
            message.contains("wasmtime.dev"),
            "names how to install it: {message}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_wasm32_smoke_stage_fails_when_its_runner_does_not_run() {
        let tool = fake_tool("fake-wasmtime-broken", 1);
        let err = wasm32_smoke_with(tool.to_str().expect("utf-8 path"))
            .expect_err("a runner that cannot report its version fails the stage");
        assert!(err.to_string().contains("--version failed"), "{err}");
    }

    #[test]
    fn ci_keeps_the_existing_stage_order_with_advisories_last() {
        // The stage list is data; assert its names and order without running
        // the stages themselves, so the contract of GH-26 is pinned: the four
        // existing stages keep their order and semantics, advisories appends.
        // GH-103 adds the spec pin before the tests that read the vendored
        // copy, and the core's wasm32 build after them; GH-111 the wasm32
        // smoke test after the build. GH-141 drops the corpus audit, which
        // sdlc-manager's check gates.
        let expected = [
            "fmt",
            "clippy",
            "spec-pin",
            "test",
            "wasm32",
            "wasm32-smoke",
            "advisories",
        ];
        let source = include_str!("tasks.rs");
        let body = source
            .split_once("pub fn ci()")
            .expect("ci exists")
            .1
            .split_once("run_stages(vec![")
            .expect("ci builds a stage list")
            .1
            .split_once("\n    ])")
            .expect("the list closes")
            .0;
        let mut found = Vec::new();
        for name in expected {
            let needle = format!("\"{name}\",");
            found.push((name, body.find(&needle)));
        }
        for window in found.windows(2) {
            let (a, pos_a) = &window[0];
            let (b, pos_b) = &window[1];
            let pos_a = pos_a.unwrap_or_else(|| panic!("stage {a} missing from ci"));
            let pos_b = pos_b.unwrap_or_else(|| panic!("stage {b} missing from ci"));
            assert!(pos_a < pos_b, "stage {a} must precede {b}");
        }
    }
}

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

//! exec as real processes: every way a program can end, in small shell scripts
//! (srd024-the-tool-kinds R1.5 to R1.10, srd023-the-run R1.9).

mod support;

use std::fmt::Write as _;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use caramel_oxide::engine::exec::{ExecEnd, ExecRequest, Precondition, StartError};
use caramel_oxide_host::CancellationToken;
use caramel_oxide_host::exec::{ExecHost, Interrupted};
use support::{HANG_GUARD, Mark, environment, install, interrupted, text_of};
use tempfile::TempDir;

/// The time limit of a test about the time limit.
const LIMIT: Duration = Duration::from_secs(1);

fn host(workspace: impl Into<PathBuf>) -> ExecHost {
    ExecHost::new(workspace, environment())
}

/// Returns a host whose programs are looked for in `path` alone.
fn host_with_path(workspace: &Path, path: &str) -> ExecHost {
    let path = ("PATH".into(), path.into());
    ExecHost::new(workspace, environment().into_iter().chain([path]))
}

fn request(program: &str, arguments: &[&str]) -> ExecRequest {
    ExecRequest {
        program: program.to_owned(),
        arguments: arguments.iter().map(|&arg| arg.into()).collect(),
        stdin: Vec::new(),
        directory: None,
        precondition: None,
    }
}

fn sh(script: &str) -> ExecRequest {
    request("sh", &["-c", script, "sh"])
}

/// Returns a request whose script holds the mark as its descriptor 3 and has said
/// so in it.
fn held_by(mark: &Mark, script: &str) -> ExecRequest {
    let script = format!("exec 3> \"$1\"; echo started >&3; {script}");
    request("sh", &["-c", &script, "sh", &mark.path()])
}

fn in_git_repo(request: ExecRequest) -> ExecRequest {
    ExecRequest {
        precondition: Some(Precondition::GitRepo),
        ..request
    }
}

async fn run(host: &ExecHost, request: &ExecRequest) -> ExecEnd {
    run_within(HANG_GUARD, host, request).await
}

async fn run_within(limit: Duration, host: &ExecHost, request: &ExecRequest) -> ExecEnd {
    let interrupt = CancellationToken::new();
    let end = host.perform(request, limit, &interrupt).await;
    end.expect("nothing interrupts it")
}

fn exited(status: i32, output: impl Into<Vec<u8>>) -> ExecEnd {
    ExecEnd::Exited {
        status,
        output: output.into(),
    }
}

fn refused(path: impl Into<String>, reason: &str) -> StartError {
    StartError::Refused {
        path: path.into(),
        reason: reason.to_owned(),
    }
}

#[tokio::test]
async fn a_program_ends_with_its_status_and_what_it_wrote() {
    let host = host(".");
    for (script, want) in [
        ("exit 0", exited(0, "")),
        ("echo a; echo; exit 1", exited(1, "a\n\n")),
        ("printf 'a\\377b' >&2; exit 255", exited(255, b"a\xffb")),
        (
            "exec > /dev/null 2>&1; sleep 0.1; exit 3",
            exited(3, Vec::new()),
        ),
        (
            "echo t; kill -KILL $$",
            ExecEnd::Killed {
                output: b"t\n".to_vec(),
            },
        ),
    ] {
        assert_eq!(run(&host, &sh(script)).await, want, "{script}");
    }
}

#[tokio::test]
async fn both_outputs_are_one_stream_in_the_order_they_were_written() {
    let script = "i=0; while [ $i -lt 500 ]; do echo out $i; echo err $i >&2; i=$((i+1)); done";
    let want = (0..500).fold(String::new(), |mut want, i| {
        // Writing to a String cannot fail.
        let _ = write!(want, "out {i}\nerr {i}\n");
        want
    });
    assert_eq!(run(&host("."), &sh(script)).await, exited(0, want));
}

#[tokio::test]
async fn a_program_gets_the_arguments_and_the_input_byte_for_byte() {
    let script = r#"printf '<%s>' "$@"; cat"#;
    let mut request = sh(script);
    let last = [b"a b".to_vec(), Vec::new(), b"\xff\n$x".to_vec()];
    request.arguments.extend(last);
    let host = host(".");
    assert_eq!(run(&host, &request).await, exited(0, b"<a b><><\xff\n$x>"));
    request.stdin = b"i\0\xfe\n".to_vec();
    let want = b"<a b><><\xff\n$x>i\0\xfe\n";
    assert_eq!(run(&host, &request).await, exited(0, want));
}

#[tokio::test]
async fn a_large_input_and_a_large_output_do_not_wait_for_each_other() {
    let five_mb: Vec<u8> = (0..=u8::MAX).cycle().take(5 * 1024 * 1024).collect();
    let request = ExecRequest {
        stdin: five_mb.clone(),
        ..sh("cat")
    };
    assert_eq!(run(&host("."), &request).await, exited(0, five_mb));
}

#[tokio::test]
async fn an_input_that_is_not_read_is_no_failure() {
    let host = host(".");
    for (script, output) in [
        ("echo hi", "hi\n"),
        ("exec <&-; sleep 0.1; echo hi", "hi\n"),
        // A process that is left behind with the input is not waited for.
        ("exec 4<&0; sleep 5 <&4 > /dev/null 2>&1 & echo hi", "hi\n"),
    ] {
        let request = ExecRequest {
            stdin: vec![b'x'; 5 * 1024 * 1024],
            ..sh(script)
        };
        assert_eq!(run(&host, &request).await, exited(0, output), "{script}");
    }
}

#[tokio::test]
async fn the_time_limit_ends_the_program_and_what_it_started() {
    for script in [
        "trap '' TERM INT HUP; sleep 600 & echo hi; sleep 600; sleep 600",
        "sleep 600 & echo hi",
    ] {
        let mark = Mark::new();
        let request = held_by(&mark, script);
        let end = run_within(LIMIT, &host("."), &request).await;
        assert_eq!(end, ExecEnd::TimedOut, "{script}");
        assert_eq!(mark.ended().await, "started\n", "{script}");
    }
}

#[tokio::test]
async fn an_interrupt_ends_the_program_and_what_it_started() {
    for script in [
        "trap '' TERM INT HUP; echo hi; sleep 600; sleep 600",
        "sleep 600 & echo hi",
        // The interrupt comes while it starts processes.
        "i=0; while [ $i -lt 100 ]; do sleep 600 & i=$((i+1)); done; wait",
    ] {
        let mut mark = Mark::new();
        let request = held_by(&mark, script);
        let (host, interrupt) = (host("."), CancellationToken::new());
        let end = host.perform(&request, HANG_GUARD, &interrupt);
        let end = interrupted(&mut mark, end, || interrupt.cancel()).await;
        assert_eq!(end, Err(Interrupted), "{script}");
        assert_eq!(mark.ended().await, "", "{script}");
        // After an interrupt no program starts.
        let mark = Mark::new();
        let request = held_by(&mark, "");
        let end = host.perform(&request, HANG_GUARD, &interrupt).await;
        assert_eq!(end, Err(Interrupted));
        assert_eq!(mark.ended().await, "", "{script}");
    }
}

#[tokio::test]
async fn a_dropped_effect_ends_the_program_and_what_it_started() {
    let mut mark = Mark::new();
    // Both processes are there when the mark says so, because a group that is
    // only dropped is killed once.
    let mut request = held_by(&mark, "");
    let script = "exec 3> \"$1\"; sleep 600 & echo started >&3; wait";
    request.arguments[1] = script.into();
    let (host, interrupt) = (host("."), CancellationToken::new());
    tokio::select! {
        end = host.perform(&request, HANG_GUARD, &interrupt) => panic!("{end:?}"),
        () = mark.started() => {}
    }
    assert_eq!(mark.ended().await, "");
}

#[tokio::test]
async fn a_process_that_holds_the_output_for_too_long_is_ended() {
    let hi = || b"hi\n".to_vec();
    let held = |status| ExecEnd::Held {
        status,
        output: hi(),
    };
    for (script, want) in [
        ("sleep 600 & echo hi", held(0)),
        ("sleep 600 & echo hi; exit 3", held(3)),
        (
            "sleep 600 & echo hi; kill -KILL $$",
            ExecEnd::Killed { output: hi() },
        ),
    ] {
        let mark = Mark::new();
        assert_eq!(
            run(&host("."), &held_by(&mark, script)).await,
            want,
            "{script}"
        );
        assert_eq!(mark.ended().await, "started\n", "{script}");
    }
}

#[tokio::test]
async fn what_a_process_writes_soon_after_the_program_ended_is_output_too() {
    let script = "(while kill -0 $$ 2> /dev/null; do :; done; echo late) & echo hi; exit 1";
    assert_eq!(run(&host("."), &sh(script)).await, exited(1, "hi\nlate\n"));
}

#[tokio::test]
async fn a_process_that_does_not_hold_the_output_lives_on() {
    let mark = Mark::new();
    // It ends with the test's directory, also when the test fails.
    let request = held_by(
        &mark,
        "{ while [ -e \"$1\" ] && [ ! -e \"$1.go\" ]; do sleep 0.1; done; echo on >&3; } \
         > /dev/null 2>&1 & echo hi",
    );
    assert_eq!(run(&host("."), &request).await, exited(0, "hi\n"));
    std::fs::write(format!("{}.go", mark.path()), "").expect("a file");
    assert_eq!(mark.ended().await, "started\non\n");
}

#[tokio::test]
async fn a_program_runs_in_its_directory_and_is_told_of_it() {
    let directory = TempDir::new().expect("a directory");
    let root = directory.path().canonicalize().expect("a path");
    let here = std::env::current_dir().expect("a directory");
    std::fs::create_dir_all(root.join("w/deep")).expect("a directory");
    symlink(root.join("w/deep"), root.join("link")).expect("a link");
    symlink(&here, root.join("here")).expect("a link");
    let (root, here) = (text_of(&root), text_of(&here));
    let (link, up) = (format!("{root}/link"), format!("{root}/link/.."));
    let (w, linked) = (format!("{root}/w"), format!("{root}/here"));
    let (deep, src) = (format!("{w}/deep"), format!("{here}/src"));
    // The workspace, the tool's `dir`, and the command's own PWD give the
    // directory the program runs in and the PWD it is told.
    for (workspace, dir, pwd, runs_in, told) in [
        (&*link, None, "/", &deep, &*link),
        // A relative directory is joined to the text of the workspace, and an
        // absolute one is left to the system.
        (&*link, Some(".."), "/", &root, &*root),
        ("/", Some(&*up), "/", &w, &*root),
        // The command's directory is named by the links of its PWD, unless
        // that leads elsewhere.
        (".", None, &*linked, &here, &*linked),
        (".", None, "/", &here, &*here),
        ("", Some("src"), "here", &src, &*src),
        ("", None, "/stale", &here, "/stale"),
    ] {
        let environment = [("PATH", "/usr/bin:/bin"), ("PWD", pwd)];
        let environment = environment.map(|(name, value)| (name.into(), value.into()));
        let host = ExecHost::new(workspace, environment);
        for (program, arguments, want) in [
            ("pwd", &["-P"][..], format!("{runs_in}\n")),
            ("env", &[], format!("PATH=/usr/bin:/bin\nPWD={told}\n")),
        ] {
            let request = ExecRequest {
                directory: dir.map(str::to_owned),
                ..request(program, arguments)
            };
            let end = run(&host, &request).await;
            assert_eq!(end, exited(0, want), "{program} in {workspace:?} {dir:?}");
        }
    }
}

#[tokio::test]
async fn a_program_gets_the_environment_of_the_command() {
    let given = [("A", "x = 1\ny"), ("EMPTY", ""), ("PATH", "/usr/bin:/bin")];
    let host = ExecHost::new("", given.map(|(name, value)| (name.into(), value.into())));
    let want = "A=x = 1\ny\nEMPTY=\nPATH=/usr/bin:/bin\n";
    assert_eq!(run(&host, &request("env", &[])).await, exited(0, want));
}

#[tokio::test]
async fn a_program_is_found_on_the_path_or_by_its_own_path() {
    let directory = TempDir::new().expect("a directory");
    let root = directory.path();
    for name in ["one", "two", "two/tool", "w", "w/sub"] {
        std::fs::create_dir(root.join(name)).expect("a directory");
    }
    std::fs::write(root.join("one/tool"), "#!/bin/sh\n").expect("a file");
    std::fs::create_dir(root.join("three")).expect("a directory");
    install(&root.join("three/tool"), "#!/bin/sh\necho \"$0\" \"$@\"\n");
    install(&root.join("w/tool"), "#!/bin/sh\necho w\n");
    let root = text_of(root);
    // Neither a file that may not be run nor a directory is the program.
    let path = format!("{root}/nope:{root}/one:{root}/two/:{root}/w/../three:/usr/bin:/bin");
    let host = host_with_path(&Path::new(&root).join("w"), &path);
    let found = run(&host, &request("tool", &["x"])).await;
    assert_eq!(found, exited(0, format!("{root}/three/tool x\n")));
    let by_path = run(&host, &request("./tool", &[])).await;
    assert_eq!(by_path, exited(0, "w\n"));
    let from_sub = ExecRequest {
        directory: Some("sub".to_owned()),
        ..request("../tool", &[])
    };
    assert_eq!(run(&host, &from_sub).await, exited(0, "w\n"));
}

#[tokio::test]
async fn a_program_that_cannot_start_says_why() {
    let directory = TempDir::new().expect("a directory");
    let root = directory.path();
    std::fs::write(root.join("plain"), "#!/bin/sh\n").expect("a file");
    let no_interpreter = install(&root.join("text"), "echo hi\n");
    let lost_interpreter = install(&root.join("lost"), "#!/nope/sh\n");
    let plain = text_of(&root.join("plain"));
    let path = format!("{}:/bin:/usr/bin", text_of(root));
    let host = host_with_path(root, &path);
    let in_directory = |directory: &str| ExecRequest {
        directory: Some(directory.to_owned()),
        ..request("/bin/sh", &["-c", "echo hi"])
    };
    let not_found = |program: &str| StartError::NotFound {
        program: program.to_owned(),
    };
    let missing = "no such file or directory";
    let long = "x".repeat(8 * 1024 * 1024);
    for (request, want) in [
        (
            request("no-such-program", &[]),
            not_found("no-such-program"),
        ),
        (request("plain", &[]), not_found("plain")),
        (request("./nope", &[]), refused("./nope", missing)),
        (request(&plain, &[]), refused(&plain, "permission denied")),
        (
            request("text", &[]),
            refused(no_interpreter, "exec format error"),
        ),
        (request("lost", &[]), refused(lost_interpreter, missing)),
        (in_directory("/nope"), refused("/bin/sh", missing)),
        (in_directory("sub"), refused("/bin/sh", missing)),
        (in_directory(&plain), refused("/bin/sh", "not a directory")),
        (
            request("/bin/sh", &["-c", "a\0b"]),
            refused("/bin/sh", "invalid argument"),
        ),
        (
            request("/bin/sh", &["-c", "exit 0", &long]),
            refused("/bin/sh", "argument list too long"),
        ),
    ] {
        let end = run(&host, &request).await;
        assert_eq!(end, ExecEnd::NotStarted(want), "{}", request.program);
    }
    let unset = ExecHost::new(root, []);
    let empty = host_with_path(root, "");
    for host in [unset, empty] {
        let end = run(&host, &sh("")).await;
        assert_eq!(end, ExecEnd::NotStarted(not_found("sh")));
    }
}

#[tokio::test]
async fn a_program_in_a_relative_entry_of_the_path_does_not_run() {
    // Tests run in the crate's directory, and the test itself is in target/.
    let test = std::env::current_exe().expect("a path");
    let name = text_of(Path::new(test.file_name().expect("a name")));
    let here = std::env::current_dir().expect("a directory");
    let up = "../".repeat(here.components().count() - 1);
    let deps = text_of(test.parent().expect("a directory"));
    let relative = format!("{up}{}", deps.trim_start_matches('/'));
    let host = host_with_path(Path::new("/"), &format!("{relative}:{deps}"));
    let end = run(&host, &request(&name, &["--list"])).await;
    let want = StartError::Relative { program: name };
    assert_eq!(end, ExecEnd::NotStarted(want));
}

#[tokio::test]
async fn git_repo_holds_in_a_repository_alone() {
    let directory = TempDir::new().expect("a directory");
    let root = directory.path();
    std::fs::create_dir_all(root.join("repository/sub")).expect("a directory");
    let mut init = Command::new("git");
    init.args(["init", "--quiet"]).arg(root.join("repository"));
    assert!(init.status().expect("git runs").success());
    let host = host(root);
    let in_directory = |directory: Option<&str>| ExecRequest {
        directory: directory.map(str::to_owned),
        ..in_git_repo(sh("echo hi"))
    };
    for directory in ["repository", "repository/sub"] {
        let end = run(&host, &in_directory(Some(directory))).await;
        assert_eq!(end, exited(0, "hi\n"), "{directory}");
    }
    let root = text_of(root);
    for (dir, written) in [
        (None, root.clone()),
        (Some("repository/.."), root.clone()),
        (Some("/."), "/.".to_owned()),
    ] {
        match run(&host, &in_directory(dir)).await {
            ExecEnd::NotGitRepo { directory, stderr } => {
                assert_eq!(directory, written);
                let stderr = String::from_utf8_lossy(&stderr);
                let words = "fatal: not a git repository";
                assert!(stderr.starts_with(words), "{stderr}");
            }
            end => panic!("{dir:?}: {end:?}"),
        }
    }
    let end = run(&host, &in_directory(Some("nope"))).await;
    let ExecEnd::GitNotStarted { directory, error } = end else {
        panic!("{end:?}");
    };
    assert_eq!(directory, format!("{root}/nope"));
    let reason = "no such file or directory";
    assert!(
        matches!(&error, StartError::Refused { reason: why, .. } if why == reason),
        "{error}"
    );
}

#[tokio::test]
async fn git_is_a_program_like_any_other() {
    let directory = TempDir::new().expect("a directory");
    let root = directory.path();
    let host = host_with_path(root, &format!("{}:/bin:/usr/bin", text_of(root)));
    let request = in_git_repo(request("/bin/sh", &["-c", "echo hi"]));
    let lost = host_with_path(root, "/nope");
    let want = ExecEnd::GitNotStarted {
        directory: text_of(root),
        error: StartError::NotFound {
            program: "git".to_owned(),
        },
    };
    assert_eq!(run(&lost, &request).await, want);
    for (ends, stderr) in [("exit 1", "why\n"), ("kill -KILL $$", "why\n")] {
        let script = format!("#!/bin/sh\necho no; echo why >&2; {ends}\n");
        install(&root.join("git"), &script);
        let want = ExecEnd::NotGitRepo {
            directory: text_of(root),
            stderr: stderr.into(),
        };
        assert_eq!(run(&host, &request).await, want, "{ends}");
    }
    // The limit holds for git too, and for the program only what git left.
    let mark = Mark::new();
    let script = format!(
        "#!/bin/sh\nexec 3> {}; echo started >&3; sleep 600\n",
        mark.path()
    );
    install(&root.join("git"), &script);
    let end = run_within(LIMIT, &host, &request).await;
    assert_eq!(end, ExecEnd::TimedOut);
    assert_eq!(mark.ended().await, "started\n");
}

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

//! The file tools on a real disk: what a path may lead to in each kind of
//! workspace, how a file is written, what is left of work that is given up, and
//! the program of a search (srd024-the-tool-kinds R10). The cases of
//! caramel-oxide-cli's `file_tools` have the faults of the disk.

mod support;

use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use caramel_oxide::engine::exec::{ExecEnd, StartError};
use caramel_oxide::engine::file::{Edit, FileEnd, FileRequest, LinkFault, PathFault, SystemFault};
use caramel_oxide_host::CancellationToken;
use caramel_oxide_host::exec::{ExecHost, Interrupted};
use caramel_oxide_host::file::FileHost;
use support::{HANG_GUARD, Mark, environment, install, interrupted, text_of};
use tempfile::TempDir;
use tokio::runtime;
use tokio::time::sleep;

/// The time limit of a test about the time limit.
const LIMIT: Duration = Duration::from_millis(200);

/// A directory `work` in one of its own, whose path has no link in it.
struct Desk {
    _directory: TempDir,
    top: PathBuf,
}

impl Desk {
    fn new() -> Self {
        let directory = TempDir::new().expect("a directory");
        let top = directory.path().canonicalize().expect("it is there");
        fs::create_dir(top.join("work")).expect("a workspace");
        Self {
            _directory: directory,
            top,
        }
    }

    fn work(&self) -> PathBuf {
        self.top.join("work")
    }

    /// Puts a file there, and the directories above it.
    fn file(&self, path: &str, text: &str) -> PathBuf {
        let path = self.top.join(path);
        fs::create_dir_all(path.parent().expect("a directory")).expect("a directory");
        fs::write(&path, text).expect("a file");
        path
    }

    fn link(&self, path: &str, target: impl AsRef<Path>) {
        symlink(target, self.top.join(path)).expect("a link");
    }

    /// Returns each path there is, from the top, with what each file has.
    fn all(&self) -> Vec<String> {
        let mut all = Vec::new();
        let mut left = vec![self.top.clone()];
        while let Some(directory) = left.pop() {
            for entry in fs::read_dir(directory).expect("a directory") {
                let path = entry.expect("an entry").path();
                let name = path.strip_prefix(&self.top).expect("it is below");
                let name = text_of(name);
                if path.is_symlink() {
                    all.push(format!("{name}@"));
                } else if path.is_dir() {
                    all.push(format!("{name}/"));
                    left.push(path);
                } else {
                    let text = fs::read_to_string(path).expect("a text");
                    all.push(format!("{name}: {text}"));
                }
            }
        }
        all.sort();
        all
    }
}

/// Returns an absolute path as one from the directory of the test.
fn relative(path: &Path) -> PathBuf {
    let here = std::env::current_dir().expect("a directory");
    let up: PathBuf = here.ancestors().skip(1).map(|_| "..").collect();
    up.join(path.strip_prefix("/").expect("an absolute path"))
}

fn host(workspace: impl Into<PathBuf>) -> FileHost {
    FileHost::new(ExecHost::new(workspace, environment()))
}

/// Returns a host that looks for the program of a search in `path` alone.
fn host_with_path(workspace: &Path, path: &str) -> FileHost {
    let path = ("PATH".into(), path.into());
    let environment = environment().into_iter().chain([path]);
    FileHost::new(ExecHost::new(workspace, environment))
}

fn read(path: &str) -> FileRequest {
    let path = path.to_owned();
    FileRequest::Read { path }
}

fn write(path: &str) -> FileRequest {
    FileRequest::Write {
        path: path.to_owned(),
        content: "new".to_owned(),
    }
}

/// An edit of what each file of these tests has.
fn edit(path: &str) -> FileRequest {
    FileRequest::Edit {
        path: path.to_owned(),
        edit: Edit {
            old: "old".to_owned(),
            new: "new".to_owned(),
        },
    }
}

fn find(path: Option<&str>) -> FileRequest {
    FileRequest::Find {
        program: "rg".to_owned(),
        arguments: vec!["--one".to_owned(), "two words".to_owned()],
        path: path.map(str::to_owned),
    }
}

/// The four tools for one path.
fn each(path: &str) -> [FileRequest; 4] {
    [read(path), write(path), edit(path), find(Some(path))]
}

async fn run(host: &FileHost, request: &FileRequest) -> FileEnd {
    let interrupt = CancellationToken::new();
    let end = host.perform(request, HANG_GUARD, &interrupt).await;
    end.expect("nothing interrupts it")
}

fn written(file: &str) -> FileEnd {
    FileEnd::Written { file: file.into() }
}

fn was_read(file: &str) -> FileEnd {
    FileEnd::Read {
        file: file.into(),
        content: b"old".into(),
    }
}

#[tokio::test]
async fn no_tool_leaves_the_workspace() {
    let desk = Desk::new();
    let outside = text_of(&desk.file("out/s", "old"));
    desk.file("work2/s", "old");
    desk.link("work/file", "../out/s");
    desk.link("work/directory", "../out");
    desk.link("work/absolute", &outside);
    desk.link("work/chain", "directory/s");
    let before = desk.all();
    let host = host(desk.work());
    for path in [
        "..",
        "../out/s",
        "../out/none",
        "d/../../out/s",
        &outside,
        "/",
        "/no-such-file",
        // Its name begins with that of the workspace.
        "../work2/s",
        "file",
        "./file/",
        "absolute",
        "chain",
        "directory",
        "directory/s",
        "directory/none",
        "directory/none/none",
    ] {
        for request in each(path) {
            let end = run(&host, &request).await;
            assert_eq!(end, FileEnd::Rejected(PathFault::Outside), "{request:?}");
        }
    }
    assert_eq!(desk.all(), before);
}

#[tokio::test]
async fn a_file_is_made_where_a_link_to_nothing_leads_in_the_workspace_alone() {
    let desk = Desk::new();
    desk.file("work/d/old", "old");
    fs::create_dir(desk.top.join("out")).expect("a directory");
    let up = desk.top.join("out/../none");
    for (link, target) in [
        ("out", Path::new("../none")),
        ("absolute", &up),
        ("chain", Path::new("out")),
        ("through", Path::new("d/../../none")),
        ("inside", Path::new("d/new")),
        ("again", Path::new("../work/d/again")),
    ] {
        desk.link(&format!("work/{link}"), target);
    }
    let before = desk.all();
    let host = host(desk.work());
    for path in ["out", "absolute", "chain", "through", "out/x", "d/../out"] {
        let end = run(&host, &write(path)).await;
        assert_eq!(end, FileEnd::Rejected(PathFault::Outside), "{path}");
        // Nothing is there, so nothing is said of where it would be.
        for request in [read(path), edit(path), find(Some(path))] {
            let end = run(&host, &request).await;
            assert_eq!(end, FileEnd::Rejected(PathFault::Missing), "{request:?}");
        }
    }
    assert_eq!(desk.all(), before);
    for path in ["inside", "again"] {
        assert_eq!(run(&host, &write(path)).await, written(path));
    }
    let after = desk.all();
    let made: Vec<_> = after.iter().filter(|path| !before.contains(path)).collect();
    assert_eq!(made, ["work/d/again: new", "work/d/new: new"]);
}

#[tokio::test]
async fn a_path_in_the_workspace_leads_to_its_file() {
    let desk = Desk::new();
    let file = text_of(&desk.file("work/d/a", "old"));
    desk.link("work/file", "d/a");
    desk.link("work/directory", "d");
    desk.link("work/up", "..");
    let host = host(desk.work());
    for path in [
        "d/a",
        "./none/../d//a/",
        "../work/d/a",
        &file,
        "file",
        "directory/a",
        "up/work/file",
    ] {
        assert_eq!(run(&host, &read(path)).await, was_read("d/a"), "{path}");
    }
    let names = vec![b"a".into()];
    let directory = FileEnd::Directory { names };
    assert_eq!(run(&host, &read("directory")).await, directory);
    let missing = FileEnd::Rejected(PathFault::Missing);
    assert_eq!(run(&host, &read("directory/none")).await, missing);
}

// agent-kernel v0.20261203.0 followed 255 links and not 256.
#[tokio::test]
async fn so_many_links_are_followed() {
    let desk = Desk::new();
    desk.file("work/l0", "old");
    for link in 1..=256 {
        desk.link(&format!("work/l{link}"), format!("l{}", link - 1));
    }
    desk.link("work/loop", "loop");
    let host = host(desk.work());
    assert_eq!(run(&host, &read("l255")).await, was_read("l0"));
    let fault = PathFault::Unresolved(LinkFault::TooManyLinks);
    for path in ["l256", "loop", "loop/x"] {
        let end = run(&host, &read(path)).await;
        assert_eq!(end, FileEnd::Rejected(fault.clone()), "{path}");
    }
}

#[tokio::test]
async fn a_workspace_that_is_a_link_has_the_files_of_its_directory() {
    let desk = Desk::new();
    let file = text_of(&desk.file("work/a", "old"));
    desk.link("link", "work");
    let host = host(desk.top.join("link"));
    for path in ["a", &file, "../work/a"] {
        assert_eq!(
            run(&host, &read(path)).await,
            was_read("../work/a"),
            "{path}"
        );
    }
    assert_eq!(run(&host, &write("n")).await, written("n"));
    assert_eq!(run(&host, &write("a")).await, written("../work/a"));
    assert_eq!(desk.all(), ["link@", "work/", "work/a: new", "work/n: new"]);
    let end = run(&host, &read("../x")).await;
    assert_eq!(end, FileEnd::Rejected(PathFault::Outside));
}

#[tokio::test]
async fn a_relative_workspace_is_the_directory_it_names() {
    // A test runs in the directory of its crate.
    for workspace in ["", ".", "./src/.."] {
        let host = host(workspace);
        let FileEnd::Read { file, .. } = run(&host, &read("src/lib.rs")).await else {
            panic!("{workspace:?} has the file");
        };
        assert_eq!(file, b"src/lib.rs", "{workspace:?}");
        let outside = FileEnd::Rejected(PathFault::Outside);
        assert_eq!(run(&host, &read("../x")).await, outside, "{workspace:?}");
    }

    let desk = Desk::new();
    let host = host(relative(&desk.work()));
    assert_eq!(run(&host, &write("d/n")).await, written("d/n"));
    assert_eq!(run(&host, &read("d/n")).await, {
        let (file, content) = (b"d/n".into(), b"new".into());
        FileEnd::Read { file, content }
    });
    assert_eq!(desk.all(), ["work/", "work/d/", "work/d/n: new"]);
}

#[tokio::test]
async fn a_missing_workspace_is_a_refusal_and_not_made() {
    let desk = Desk::new();
    let none = desk.top.join("none");
    let host = host(&none);
    let fault = LinkFault::System(SystemFault {
        call: "lstat",
        path: text_of(&none),
        reason: "no such file or directory".to_owned(),
    });
    for request in each("a") {
        let want = FileEnd::Rejected(PathFault::NoWorkspace(fault.clone()));
        assert_eq!(run(&host, &request).await, want, "{request:?}");
    }
    assert_eq!(desk.all(), ["work/"]);
}

#[tokio::test]
async fn a_file_that_is_written_stays_the_same_file() {
    let desk = Desk::new();
    let host = host(desk.work());
    for (request, name) in [(write("a"), "a"), (edit("b"), "b")] {
        let file = desk.file(&format!("work/{name}"), "old");
        let other = desk.work().join(format!("{name}-too"));
        fs::hard_link(&file, &other).expect("a second name");
        let number = file.metadata().expect("a file").ino();
        assert_eq!(run(&host, &request).await, written(name));
        assert_eq!(fs::read_to_string(&other).expect("a file"), "new");
        assert_eq!(file.metadata().expect("a file").ino(), number);
    }
}

/// What ends the work on a named pipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stop {
    AtLimit,
    Interrupt,
    /// What is written to the pipe.
    Never,
}

/// Edits a named pipe, which is read once something is written to it. That comes
/// after a stop, and a file takes the pipe's place right before it. Returns the
/// end, and what the file has when no thread works any more.
fn edit_of_a_pipe(stop: Stop) -> (Result<FileEnd, Interrupted>, String) {
    let desk = Desk::new();
    let pipe = desk.work().join("a");
    let made = Command::new("mkfifo").arg(&pipe).status();
    assert!(made.expect("mkfifo runs").success());
    let file = desk.file("file", "old");
    let (go, gone) = mpsc::channel();
    let writer = thread::spawn({
        let pipe = pipe.clone();
        move || {
            gone.recv().expect("the work goes on");
            // It waits for the reader.
            let mut writer = File::options().write(true).open(&pipe).expect("a pipe");
            fs::rename(file, pipe).expect("another file");
            writer.write_all(b"old").expect("a reader");
        }
    });
    if stop == Stop::Never {
        go.send(()).expect("a writer");
    }
    let mut runtime = runtime::Builder::new_current_thread();
    let runtime = runtime.enable_all().build().expect("a runtime");
    let end = runtime.block_on(async {
        let interrupt = CancellationToken::new();
        let limit = if stop == Stop::AtLimit {
            LIMIT
        } else {
            HANG_GUARD
        };
        let (host, request) = (host(desk.work()), edit("a"));
        let end = host.perform(&request, limit, &interrupt);
        let stopped = async {
            if stop == Stop::Interrupt {
                sleep(LIMIT).await;
                interrupt.cancel();
            }
        };
        tokio::join!(end, stopped).0
    });
    // Nothing waits for it when the work had its end.
    let _ = go.send(());
    writer.join().expect("no panic");
    // It waits for its threads.
    drop(runtime);
    (end, fs::read_to_string(pipe).expect("a file"))
}

#[test]
fn work_that_is_given_up_writes_nothing_later() {
    for (stop, end, left) in [
        (Stop::Never, Ok(written("a")), "new"),
        (Stop::AtLimit, Ok(FileEnd::TimedOut), "old"),
        (Stop::Interrupt, Err(Interrupted), "old"),
    ] {
        let want = (end, left.to_owned());
        assert_eq!(edit_of_a_pipe(stop), want, "{stop:?}");
    }
}

#[tokio::test]
async fn an_interrupted_run_begins_no_work() {
    let desk = Desk::new();
    desk.file("work/a", "old");
    let before = desk.all();
    let interrupt = CancellationToken::new();
    interrupt.cancel();
    let host = host(desk.work());
    for request in each("a") {
        let end = host.perform(&request, HANG_GUARD, &interrupt).await;
        assert_eq!(end, Err(Interrupted), "{request:?}");
    }
    assert_eq!(desk.all(), before);
}

#[tokio::test]
async fn a_search_gets_its_arguments_and_an_absolute_path() {
    let desk = Desk::new();
    fs::create_dir(desk.work().join("d")).expect("a directory");
    desk.link("work/directory", "d");
    desk.link("link", "work");
    let bin = desk.top.join("bin");
    fs::create_dir(&bin).expect("a directory");
    let script = "#!/bin/sh\necho said >&2\n/bin/pwd -P\nprintf '<%s>' \"$@\"\nexit 3\n";
    install(&bin.join("rg"), script);
    let (work, path) = (text_of(&desk.work()), text_of(&bin));
    for workspace in [desk.work(), desk.top.join("link")] {
        let host = host_with_path(&workspace, &path);
        for (searched, last) in [
            (None, String::new()),
            (Some("./d/"), format!("<{work}/d>")),
            (Some("directory"), format!("<{work}/d>")),
            (Some("."), format!("<{work}>")),
        ] {
            let end = run(&host, &find(searched)).await;
            let output = format!("{work}\n<--one><two words>{last}");
            let (status, output) = (3, output.into_bytes());
            let want = FileEnd::Found(ExecEnd::Exited { status, output });
            assert_eq!(end, want, "{searched:?}");
        }
    }
}

#[tokio::test]
async fn a_search_whose_program_does_not_start_says_why() {
    let desk = Desk::new();
    let bin = desk.top.join("bin");
    fs::create_dir(&bin).expect("a directory");
    let rg = install(&bin.join("rg"), "#!/bin/sh\n");
    let program = || "rg".to_owned();
    let not_started = |error| FileEnd::Found(ExecEnd::NotStarted(error));

    let empty = host_with_path(&desk.work(), &text_of(&desk.work()));
    let error = StartError::NotFound { program: program() };
    assert_eq!(run(&empty, &find(None)).await, not_started(error));

    let relative = host_with_path(&desk.work(), &text_of(&relative(&bin)));
    let error = StartError::Relative { program: program() };
    assert_eq!(run(&relative, &find(None)).await, not_started(error));

    // Without a path no tool looks for the workspace.
    let missing = host_with_path(&desk.top.join("none"), &text_of(&bin));
    let error = StartError::Refused {
        path: rg,
        reason: "no such file or directory".to_owned(),
    };
    assert_eq!(run(&missing, &find(None)).await, not_started(error));
}

#[tokio::test]
async fn a_search_ends_with_its_processes() {
    let desk = Desk::new();
    let bin = desk.top.join("bin");
    fs::create_dir(&bin).expect("a directory");
    let script = "#!/bin/sh\nexec 3> \"$1\"\necho started >&3\n/bin/sleep 1000 & wait\n";
    install(&bin.join("rg"), script);
    let host = host_with_path(&desk.work(), &text_of(&bin));
    let held_by = |mark: &Mark| FileRequest::Find {
        program: "rg".to_owned(),
        arguments: vec![mark.path()],
        path: None,
    };
    let interrupt = CancellationToken::new();

    let mut mark = Mark::new();
    let request = held_by(&mark);
    let end = host.perform(&request, HANG_GUARD, &interrupt);
    let end = interrupted(&mut mark, end, || interrupt.cancel()).await;
    assert_eq!(end, Err(Interrupted));
    mark.ended().await;

    let mark = Mark::new();
    let interrupt = CancellationToken::new();
    let end = host.perform(&held_by(&mark), LIMIT, &interrupt).await;
    assert_eq!(end, Ok(FileEnd::TimedOut));
    mark.ended().await;
}

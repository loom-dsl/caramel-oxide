// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The vendored Loom specification: taking it from a loom-specification
//! checkout at its frozen tag, and checking the copy against its pin.
//!
//! The copy lives in the repository so the tests and the merge gate's
//! trial-merge worktree read the same bytes with no checkout beside them. The
//! pin records where the copy came from and each file's SHA-256; the check
//! needs only the copy and the pin.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::audit;

/// The repository the specification is taken from, as the pin records it.
const REPOSITORY: &str = "mesh-intelligence/loom-specification";

/// The frozen release tag the copy is taken at. A later release is taken by
/// changing this and re-vendoring, in its own issue.
const TAG: &str = "loom-specification/v2.0.0";

/// The specification's directory at the tag, vendored whole.
const SPEC_DIR: &str = "v2.0";

/// Where the copy lives, relative to the workspace root. The core's tests and
/// conformance harness read it; `SPEC_DIR` sits beneath it, so the paths
/// language.yaml names resolve as they do in loom-specification.
const VENDOR_ROOT: &str = "crates/caramel-oxide/tests/loom-specification";

/// The pin, relative to `VENDOR_ROOT`.
const PIN_FILE: &str = "pin.yaml";

/// The checkout read when none is named, relative to the workspace root.
const DEFAULT_CHECKOUT: &str = "../loom-specification";

const GIT: &str = "git";

/// The git file modes of the regular files a copy may hold.
const REGULAR_MODES: [&str; 2] = ["100644", "100755"];

/// The comment the pin opens with; serde writes no comments of its own.
const PIN_HEADER: &str = "\
# Copyright (c) 2026 Petar Djukic. All rights reserved.
# SPDX-License-Identifier: MIT
#
# Written by `cargo xtask vendor-spec`, which takes v2.0/ from a
# loom-specification checkout at the tag below; `cargo xtask ci` checks every
# vendored file against its SHA-256 here. Re-vendor rather than edit by hand.

";

/// Where the vendored copy came from, and what each of its files hashes to.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pin {
    repository: String,
    tag: String,
    commit: String,
    directory: String,
    /// Each file's path, as in loom-specification, and its SHA-256 in hex.
    files: BTreeMap<String, String>,
}

/// One file of the specification directory at the tag, as git lists it.
#[derive(Debug, PartialEq, Eq)]
struct Blob {
    object: String,
    path: String,
}

/// Vendors the specification from `checkout`, or from the loom-specification
/// checkout beside this repository, and writes its pin.
///
/// # Errors
///
/// Returns an error when git cannot read the tag in the checkout, when the
/// directory at the tag holds anything but regular files, or when the copy or
/// the pin cannot be written.
pub fn vendor_spec(checkout: Option<PathBuf>) -> Result<()> {
    let root = audit::workspace_root();
    let checkout = checkout.unwrap_or_else(|| root.join(DEFAULT_CHECKOUT));
    let pin = vendor(&checkout, &root.join(VENDOR_ROOT))?;
    println!(
        "vendor-spec: {} files of {SPEC_DIR}/ at {} ({}) into {VENDOR_ROOT}",
        pin.files.len(),
        pin.tag,
        pin.commit
    );
    Ok(())
}

/// Checks the vendored copy against its pin.
///
/// # Errors
///
/// Returns an error when the pin cannot be read or names another release than
/// this repository takes, or when a vendored file differs from its pin, is
/// missing, or is not in the pin. Every such file prints before the error.
pub fn check_pin() -> Result<()> {
    let pin = check_pin_at(&audit::workspace_root().join(VENDOR_ROOT))?;
    println!(
        "spec-pin: {} files match {} ({})",
        pin.files.len(),
        pin.tag,
        pin.commit
    );
    Ok(())
}

/// Takes `SPEC_DIR` from `checkout` at `TAG` into `root`, replacing any copy
/// there, and writes the pin beside it.
///
/// Every byte is read with git from the tag's tree, never from the checkout's
/// working tree, so local edits in the checkout cannot reach the copy.
fn vendor(checkout: &Path, root: &Path) -> Result<Pin> {
    let peeled = format!("{TAG}^{{commit}}");
    let commit = String::from_utf8(git(checkout, &["rev-parse", "--verify", &peeled])?)
        .context("git printed a commit id that is not UTF-8")?
        .trim()
        .to_owned();
    // Every file is read before the old copy is touched, so a failed read leaves it whole.
    let contents = read_at_tag(checkout)?;
    let pin = Pin {
        repository: REPOSITORY.to_owned(),
        tag: TAG.to_owned(),
        commit,
        directory: SPEC_DIR.to_owned(),
        files: write_copy(root, contents)?,
    };
    let text = serde_yaml::to_string(&pin).context("writing the pin as YAML")?;
    write_file(
        &root.join(PIN_FILE),
        format!("{PIN_HEADER}{text}").as_bytes(),
    )?;
    Ok(pin)
}

/// Reads every file of `SPEC_DIR` in `checkout` at `TAG`, with its path.
fn read_at_tag(checkout: &Path) -> Result<Vec<(String, Vec<u8>)>> {
    let listing = git(
        checkout,
        &["ls-tree", "-r", "-z", "--full-tree", TAG, "--", SPEC_DIR],
    )?;
    let blobs = parse_listing(&listing)?;
    ensure!(
        !blobs.is_empty(),
        "{TAG} has no {SPEC_DIR}/ in {}",
        checkout.display()
    );
    blobs
        .into_iter()
        .map(|blob| {
            Ok((
                blob.path,
                git(checkout, &["cat-file", "blob", &blob.object])?,
            ))
        })
        .collect()
}

/// Replaces the copy under `root` with `contents`, returning each file's
/// SHA-256 by path.
fn write_copy(root: &Path, contents: Vec<(String, Vec<u8>)>) -> Result<BTreeMap<String, String>> {
    let target = root.join(SPEC_DIR);
    if target.exists() {
        fs::remove_dir_all(&target)
            .with_context(|| format!("removing the old copy at {}", target.display()))?;
    }
    let mut files = BTreeMap::new();
    for (path, bytes) in contents {
        write_file(&root.join(&path), &bytes)?;
        files.insert(path, sha256_hex(&bytes));
    }
    Ok(files)
}

/// Checks the copy under `root` against the pin beside it.
fn check_pin_at(root: &Path) -> Result<Pin> {
    let path = root.join(PIN_FILE);
    let text =
        fs::read_to_string(&path).with_context(|| format!("reading the pin {}", path.display()))?;
    let pin: Pin = serde_yaml::from_str(&text)
        .with_context(|| format!("parsing the pin {}", path.display()))?;
    ensure!(
        pin.repository == REPOSITORY && pin.tag == TAG && pin.directory == SPEC_DIR,
        "the pin takes {}/ from {} at {}, and this repository takes {SPEC_DIR}/ from \
         {REPOSITORY} at {TAG}: re-vendor with cargo xtask vendor-spec",
        pin.directory,
        pin.repository,
        pin.tag
    );
    let problems = pin_problems(root, &pin)?;
    if !problems.is_empty() {
        for problem in &problems {
            println!("spec-pin: {problem}");
        }
        bail!("spec-pin found {} problems", problems.len());
    }
    Ok(pin)
}

/// Returns one line for every file that differs from the pin, is missing, or
/// is vendored without being pinned.
fn pin_problems(root: &Path, pin: &Pin) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    for (path, want) in &pin.files {
        match fs::read(root.join(path)) {
            Ok(bytes) if sha256_hex(&bytes) == *want => {}
            Ok(_) => problems.push(format!("{path}: its SHA-256 differs from the pin")),
            Err(_) => problems.push(format!("{path}: pinned but not vendored")),
        }
    }
    for path in list_files(&root.join(SPEC_DIR), SPEC_DIR)? {
        if !pin.files.contains_key(&path) {
            problems.push(format!("{path}: vendored but not pinned"));
        }
    }
    Ok(problems)
}

/// Parses `git ls-tree -r -z` output into the blobs it lists.
///
/// A copy holds regular files only: a symbolic link or a submodule would
/// vendor as something other than the bytes the pin hashes.
fn parse_listing(listing: &[u8]) -> Result<Vec<Blob>> {
    let text = std::str::from_utf8(listing).context("git listed a path that is not UTF-8")?;
    let mut blobs = Vec::new();
    for record in text.split('\0').filter(|record| !record.is_empty()) {
        let Some((meta, path)) = record.split_once('\t') else {
            bail!("git listed a record with no path: {record:?}");
        };
        let fields: Vec<&str> = meta.split(' ').collect();
        let [mode, kind, object] = fields[..] else {
            bail!("git listed a record not of the form <mode> <type> <object>: {record:?}");
        };
        ensure!(
            kind == "blob" && REGULAR_MODES.contains(&mode),
            "{path} is a {kind} with mode {mode}, and the copy holds regular files only"
        );
        ensure!(
            is_vendorable(path),
            "{path} is not a plain path under {SPEC_DIR}/"
        );
        blobs.push(Blob {
            object: object.to_owned(),
            path: path.to_owned(),
        });
    }
    Ok(blobs)
}

/// Reports whether `path` lies under `SPEC_DIR` with no step that could
/// escape it.
fn is_vendorable(path: &str) -> bool {
    path.starts_with(&format!("{SPEC_DIR}/"))
        && path
            .split('/')
            .all(|step| !step.is_empty() && step != "." && step != "..")
}

/// Lists every file under `dir`, recursively, as paths that start with
/// `prefix` and separate their steps with `/`.
fn list_files(dir: &Path, prefix: &str) -> Result<BTreeSet<String>> {
    let mut files = BTreeSet::new();
    if !dir.is_dir() {
        return Ok(files);
    }
    let entries = fs::read_dir(dir).with_context(|| format!("listing {}", dir.display()))?;
    for entry in entries {
        let entry = entry.with_context(|| format!("listing {}", dir.display()))?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            bail!("{} holds a file name that is not UTF-8", dir.display());
        };
        let path = format!("{prefix}/{name}");
        if entry.file_type()?.is_dir() {
            files.extend(list_files(&entry.path(), &path)?);
        } else {
            files.insert(path);
        }
    }
    Ok(files)
}

/// Writes `bytes` to `path`, creating the directories above it.
fn write_file(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    fs::write(path, bytes).with_context(|| format!("writing {}", path.display()))
}

/// Returns the SHA-256 of `bytes` in lowercase hex.
fn sha256_hex(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        // Writing to a String cannot fail.
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

/// Runs git in `checkout` and returns what it printed.
///
/// # Errors
///
/// Returns an error naming the command when git cannot be spawned or exits
/// unsuccessfully, carrying what git printed to standard error.
fn git(checkout: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new(GIT)
        .arg("-C")
        .arg(checkout)
        .args(args)
        .output()
        .with_context(|| format!("running {GIT}: is it on PATH?"))?;
    if !output.status.success() {
        bail!(
            "{GIT} {} in {} failed: {}",
            args.join(" "),
            checkout.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(output.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh directory under `target/` for one test.
    fn scratch(name: &str) -> PathBuf {
        let dir = audit::workspace_root()
            .join("target/vendor-fixtures")
            .join(name);
        // Best-effort: a leftover from an earlier run may not exist.
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create the scratch directory");
        dir
    }

    /// Builds a pinned copy by hand: two files and a pin naming both.
    fn pinned_copy(name: &str) -> PathBuf {
        let root = scratch(name);
        let mut files = BTreeMap::new();
        for (path, text) in [("v2.0/a.yaml", "a: 1\n"), ("v2.0/sub/b.yaml", "b: 2\n")] {
            write_file(&root.join(path), text.as_bytes()).expect("write a vendored file");
            files.insert(path.to_owned(), sha256_hex(text.as_bytes()));
        }
        let pin = Pin {
            repository: REPOSITORY.to_owned(),
            tag: TAG.to_owned(),
            commit: "0".repeat(40),
            directory: SPEC_DIR.to_owned(),
            files,
        };
        let text = serde_yaml::to_string(&pin).expect("the pin serializes");
        write_file(&root.join(PIN_FILE), text.as_bytes()).expect("write the pin");
        root
    }

    /// Runs git in `dir` for a fixture, with no hook, signing, or identity of
    /// the machine's own configuration taking part.
    fn fixture_git(dir: &Path, args: &[&str]) {
        let mut all = vec![
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "tag.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ];
        all.extend_from_slice(args);
        git(dir, &all).expect("fixture git command succeeds");
    }

    #[test]
    fn the_repository_copy_matches_its_pin() {
        let pin = check_pin_at(&audit::workspace_root().join(VENDOR_ROOT))
            .expect("the vendored specification matches its pin");
        assert_eq!(pin.tag, TAG);
        assert!(
            pin.files.contains_key("v2.0/language.yaml"),
            "language.yaml is vendored"
        );
    }

    #[test]
    fn vendoring_reads_the_tag_and_never_the_working_tree() {
        let checkout = scratch("vendor-checkout");
        fixture_git(&checkout, &["init", "-q"]);
        write_file(&checkout.join("v2.0/language.yaml"), b"tagged\n").expect("write");
        write_file(&checkout.join("v2.0/fixtures/f.yaml"), b"f: 1\n").expect("write");
        write_file(&checkout.join("outside.yaml"), b"o: 1\n").expect("write");
        fixture_git(&checkout, &["add", "."]);
        fixture_git(&checkout, &["commit", "-q", "-m", "fixture"]);
        fixture_git(&checkout, &["tag", TAG]);
        write_file(&checkout.join("v2.0/language.yaml"), b"edited\n").expect("edit");
        write_file(&checkout.join("v2.0/untracked.yaml"), b"u: 1\n").expect("write");

        let root = scratch("vendor-copy");
        let pin = vendor(&checkout, &root).expect("vendoring succeeds");

        let head = git(&checkout, &["rev-parse", "HEAD"]).expect("rev-parse");
        assert_eq!(pin.commit, String::from_utf8_lossy(&head).trim());
        let paths: Vec<&str> = pin.files.keys().map(String::as_str).collect();
        assert_eq!(paths, ["v2.0/fixtures/f.yaml", "v2.0/language.yaml"]);
        let language = fs::read(root.join("v2.0/language.yaml")).expect("read the copy");
        assert_eq!(
            language, b"tagged\n",
            "the tag's bytes, not the working tree's"
        );
        check_pin_at(&root).expect("a fresh copy matches its own pin");
    }

    #[test]
    fn the_pin_check_reports_every_file_that_drifted() {
        let root = pinned_copy("drifted");
        fs::write(root.join("v2.0/a.yaml"), "a: 2\n").expect("change a file");
        fs::remove_file(root.join("v2.0/sub/b.yaml")).expect("remove a file");
        fs::write(root.join("v2.0/c.yaml"), "c: 3\n").expect("add a file");

        let pin = serde_yaml::from_str(&fs::read_to_string(root.join(PIN_FILE)).expect("read"))
            .expect("parse the pin");
        let problems = pin_problems(&root, &pin).expect("the copy lists");
        assert_eq!(
            problems,
            [
                "v2.0/a.yaml: its SHA-256 differs from the pin",
                "v2.0/sub/b.yaml: pinned but not vendored",
                "v2.0/c.yaml: vendored but not pinned",
            ]
        );
        let err = check_pin_at(&root).expect_err("a drifted copy fails the check");
        assert!(
            err.to_string().contains("3 problems"),
            "counts the problems: {err}"
        );
    }

    #[test]
    fn the_pin_check_refuses_a_pin_for_another_release() {
        let root = pinned_copy("another-release");
        let path = root.join(PIN_FILE);
        let text = fs::read_to_string(&path).expect("read the pin");
        fs::write(&path, text.replace(TAG, "loom-specification/v9.9.9")).expect("write");
        let err = check_pin_at(&root).expect_err("a pin for another tag fails");
        assert!(
            err.to_string().contains("v9.9.9"),
            "names the pinned tag: {err}"
        );
    }

    #[test]
    fn the_listing_takes_regular_files_under_the_directory_only() {
        let good = [
            "100644 blob aaaa\tv2.0/a.yaml",
            "100755 blob bbbb\tv2.0/run.sh",
            "",
        ]
        .join("\0");
        let blobs = parse_listing(good.as_bytes()).expect("regular files parse");
        assert_eq!(blobs.len(), 2);
        assert_eq!(blobs[1].path, "v2.0/run.sh");

        let refused = [
            ("a symbolic link", "120000 blob cccc\tv2.0/link"),
            ("a submodule", "160000 commit dddd\tv2.0/module"),
            (
                "a path outside the directory",
                "100644 blob eeee\tother/a.yaml",
            ),
            ("a path that climbs", "100644 blob ffff\tv2.0/../a.yaml"),
            ("a record with no path", "100644 blob 0000"),
        ];
        for (name, record) in refused {
            assert!(parse_listing(record.as_bytes()).is_err(), "refuses {name}");
        }
    }
}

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

//! `cargo xtask release`: the release of caramel-oxide, for macOS on arm64
//! alone (ARCHITECTURE decision 17, st038-a-published-release R1, GH-328).
//!
//! The task builds the engine and the choosing program with the version of the
//! tag `caramel-oxide/v0.YYYYMMDD.N` at HEAD, or with none, and with HEAD's
//! commit when the checkout is unchanged (srd023-the-run R1.8). It lays them out
//! under target/release-files beside SHA256SUMS and the installer, reads them
//! back against SHA256SUMS, and asks the built engine for its version. With
//! `--publish`, at the tag and in an unchanged checkout, it makes the GitHub
//! release of the tag with the four files. The release skill tags the commit,
//! with the owner's yes; this task tags nothing.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

use crate::vendor::sha256_hex;
use crate::{git, version};

/// What the tag of a release begins with, before its version.
const TAG_PREFIX: &str = "caramel-oxide/v";

/// The repository whose GitHub release `--publish` makes.
const REPOSITORY: &str = "mesh-intelligence/caramel-oxide";

/// The system and the processor that a release is built on and for: macOS on
/// arm64 alone, as Rust names them (decision 17).
const OS: &str = "macos";
const ARCH: &str = "aarch64";

/// The variables that tell the build its release and its commit
/// (srd023-the-run R1.8).
const RELEASE_VARIABLE: &str = "CARAMEL_OXIDE_RELEASE";
const COMMIT_VARIABLE: &str = "CARAMEL_OXIDE_COMMIT";

/// The engine's package, and the engine.
const ENGINE_PACKAGE: &str = "caramel-oxide-cli";
const ENGINE: &str = "caramel-oxide";

/// The choosing program of decision 16, whose package has its name.
const CHOOSER: &str = "caramel-oxide-chooser";

/// The programs of a release, in the order of their names.
const PROGRAMS: [&str; 2] = [ENGINE, CHOOSER];

/// The file with the SHA-256 of each program.
const SUMS: &str = "SHA256SUMS";

/// The installer, at the root of the repository and in each release.
const INSTALLER: &str = "install.sh";

/// The four files of a release, as the GitHub release holds them.
const FILES: [&str; 4] = [ENGINE, CHOOSER, SUMS, INSTALLER];

/// Where cargo puts what it builds, and where the files of a release are laid
/// out, under the workspace's root.
const TARGET: &str = "target";
const LAID_OUT: &str = "release-files";

/// What the line of `--version` says of a build that was told no commit, and
/// what its bracket begins with for a build that was told no release.
const NO_COMMIT: &str = "build of no named commit)";
const NO_RELEASE: &str = " (no release, ";

/// What gh says of a tag that has no release.
const NO_SUCH_RELEASE: &str = "release not found";

/// A release that a tag names.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Release {
    /// The tag, `caramel-oxide/v0.YYYYMMDD.N`.
    tag: String,
    /// Its version, 0.YYYYMMDD.N.
    version: String,
}

impl Release {
    /// Returns the release that `tag` names.
    ///
    /// # Errors
    ///
    /// Returns an error when the tag is no tag of a release, or when its version
    /// is not of the date scheme.
    fn from_tag(tag: &str) -> Result<Self> {
        let version = tag.strip_prefix(TAG_PREFIX).with_context(|| {
            format!("{tag} is no tag of a release, which begins with {TAG_PREFIX}")
        })?;
        ensure!(
            is_date_version(version),
            "the tag {tag} names the version {version}, and a release's is 0.YYYYMMDD.N"
        );
        let (tag, version) = (tag.to_owned(), version.to_owned());
        Ok(Self { tag, version })
    }
}

/// Builds the release of HEAD, lays out its files, and checks them; with
/// `publish`, makes the GitHub release of its tag too (decision 17).
///
/// # Errors
///
/// Returns an error when the host is not macOS on arm64, when HEAD has more than
/// one tag of a release or one whose version is not of the date scheme, when the
/// installer is not there, when the build fails, and when a file does not match
/// SHA256SUMS or the engine does not name the version that it was built with.
/// With `publish`, returns one when HEAD has no tag of a release, when the
/// checkout is changed, when the tag has a release already, and when gh fails.
pub fn release(publish: bool) -> Result<()> {
    refuse_other_host(std::env::consts::OS, std::env::consts::ARCH)?;
    let root = crate::workspace_root();
    let release = tagged(&root)?;
    let commit = unchanged_commit(&root)?;
    let to_publish = if publish {
        let release = publishable(release.clone(), commit.as_deref())?;
        ensure!(
            !published(&release)?,
            "{REPOSITORY} has a release of {} already: a tag is released once, so tag the \
             next 0.YYYYMMDD.N",
            release.tag
        );
        Some(release)
    } else {
        None
    };
    match &release {
        Some(release) => println!("release: {} is at HEAD", release.tag),
        None => println!("release: HEAD has no tag {TAG_PREFIX}*, so the build is of no release"),
    }
    match &commit {
        Some(commit) => println!("release: the checkout is unchanged at {commit}"),
        None => println!("release: the checkout is changed, so the build names no commit"),
    }
    let installer = root.join(INSTALLER);
    ensure!(
        installer.is_file(),
        "{} is not there, and a release holds the installer",
        installer.display()
    );

    let target = root.join(TARGET);
    let mut cargo = build_command(&root, &target, release.as_ref(), commit.as_deref());
    let status = cargo.status().context("running cargo: is it on PATH?")?;
    ensure!(status.success(), "the release build failed");

    let files = target.join(LAID_OUT);
    lay_out(&files, &target.join("release"), &installer)?;
    let sums = fs::read_to_string(files.join(SUMS))
        .with_context(|| format!("reading {}", files.join(SUMS).display()))?;
    check(&files, &sums)?;
    let engine = files.join(ENGINE);
    let line = version::of(&engine)?;
    ensure!(
        names(&line, release.as_ref(), commit.as_deref()),
        "{} --version says `{line}`, and not the release and the commit that it was built with",
        engine.display()
    );
    println!("release: {} are in {}", FILES.join(", "), files.display());
    println!("release: {line}");
    print!("{sums}");

    if let Some(release) = to_publish {
        let mut gh = publish_command(&release, &files);
        let status = gh.status().context("running gh: is it on PATH?")?;
        ensure!(status.success(), "gh release create {} failed", release.tag);
        println!("release: {REPOSITORY} has the release {}", release.tag);
    }
    Ok(())
}

/// Refuses a host other than macOS on arm64, which a release is for alone
/// (decision 17).
fn refuse_other_host(os: &str, arch: &str) -> Result<()> {
    ensure!(
        (os, arch) == (OS, ARCH),
        "a release is built on macOS on arm64 alone, and this is {os} on {arch}"
    );
    Ok(())
}

/// Returns the release that a tag at HEAD of `checkout` names, or none.
///
/// # Errors
///
/// Returns an error when git fails, and as [`release_of`] does.
fn tagged(checkout: &Path) -> Result<Option<Release>> {
    let pattern = format!("{TAG_PREFIX}*");
    let listed = git::run(
        checkout,
        &["tag", "--points-at", "HEAD", "--list", &pattern],
    )?;
    release_of(&String::from_utf8_lossy(&listed))
}

/// Returns the release that `listed`, the tags of a release at HEAD as git
/// lists them, names, or none when there is none.
///
/// # Errors
///
/// Returns an error naming the tags when there is more than one, and when the
/// one names no version of the date scheme.
fn release_of(listed: &str) -> Result<Option<Release>> {
    let tags: Vec<&str> = listed
        .lines()
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .collect();
    match tags[..] {
        [] => Ok(None),
        [tag] => Release::from_tag(tag).map(Some),
        _ => bail!(
            "HEAD has more than one tag of a release, {}, and a commit is one release",
            tags.join(", ")
        ),
    }
}

/// Returns whether `version` is of the program's date scheme, 0.YYYYMMDD.N: zero,
/// a day with its month and its day in their ranges, and the number of the
/// release of that day, with no leading zero.
fn is_date_version(version: &str) -> bool {
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let mut parts = version.split('.');
    let (Some("0"), Some(day), Some(number), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let within = |range: std::ops::Range<usize>, low: u8, high: u8| {
        let value = day.get(range).and_then(|text| text.parse::<u8>().ok());
        value.is_some_and(|value| (low..=high).contains(&value))
    };
    day.len() == 8
        && digits(day)
        && within(4..6, 1, 12)
        && within(6..8, 1, 31)
        && digits(number)
        && (number == "0" || !number.starts_with('0'))
}

/// Returns HEAD's full name when `checkout` is unchanged, and none when it is
/// changed, because a build of it would then be of no commit.
///
/// # Errors
///
/// Returns an error when git fails.
fn unchanged_commit(checkout: &Path) -> Result<Option<String>> {
    let changed = git::run(checkout, &["status", "--porcelain"])?;
    if !changed.is_empty() {
        return Ok(None);
    }
    let head = git::run(checkout, &["rev-parse", "HEAD"])?;
    Ok(Some(String::from_utf8_lossy(&head).trim().to_owned()))
}

/// Returns the release to publish: the one that a tag at HEAD names, of an
/// unchanged checkout.
///
/// # Errors
///
/// Returns an error saying what is missing.
fn publishable(release: Option<Release>, commit: Option<&str>) -> Result<Release> {
    let release = release.with_context(|| {
        format!(
            "HEAD has no tag {TAG_PREFIX}*, and --publish makes the release of one: the release \
             skill tags the commit"
        )
    })?;
    ensure!(
        commit.is_some(),
        "the checkout is changed, and --publish makes the release of {} from the commit alone",
        release.tag
    );
    Ok(release)
}

/// Returns whether `release`'s tag has a GitHub release already.
///
/// # Errors
///
/// Returns an error when gh cannot be started, or fails for another reason
/// than that there is no such release.
fn published(release: &Release) -> Result<bool> {
    let output = Command::new("gh")
        .args(["release", "view", &release.tag, "--repo", REPOSITORY])
        .output()
        .context("running gh: is it on PATH?")?;
    let said = String::from_utf8_lossy(&output.stderr);
    viewed(&release.tag, output.status.success(), &said)
}

/// Returns whether gh found a release of `tag`, from whether `gh release view`
/// succeeded and what it `said` on standard error.
///
/// # Errors
///
/// Returns an error with what gh said when it failed for another reason than
/// that there is no such release.
fn viewed(tag: &str, succeeded: bool, said: &str) -> Result<bool> {
    if succeeded {
        return Ok(true);
    }
    ensure!(
        said.contains(NO_SUCH_RELEASE),
        "gh release view {tag} --repo {REPOSITORY} failed: {}",
        said.trim()
    );
    Ok(false)
}

/// Returns the build of both programs into `target`, told the release and the
/// commit, or that there is none of either. An empty value says none, so that a
/// value of the environment does not reach the build (srd023-the-run R1.8).
fn build_command(
    root: &Path,
    target: &Path,
    release: Option<&Release>,
    commit: Option<&str>,
) -> Command {
    let mut cargo = Command::new("cargo");
    cargo
        .args(["build", "--release", "--locked", "--target-dir"])
        .arg(target)
        .args(["--package", ENGINE_PACKAGE, "--bin", ENGINE])
        .args(["--package", CHOOSER, "--bin", CHOOSER])
        .env(
            RELEASE_VARIABLE,
            release.map_or("", |release| &release.version),
        )
        .env(COMMIT_VARIABLE, commit.unwrap_or_default())
        .current_dir(root);
    cargo
}

/// Lays out the files of a release in `files`, in place of what was there: the
/// programs that a build made in `built`, SHA256SUMS of them, and `installer`.
///
/// # Errors
///
/// Returns an error naming the file that cannot be read or written.
fn lay_out(files: &Path, built: &Path, installer: &Path) -> Result<()> {
    if let Err(error) = fs::remove_dir_all(files)
        && error.kind() != ErrorKind::NotFound
    {
        return Err(error).with_context(|| format!("removing {}", files.display()));
    }
    fs::create_dir_all(files).with_context(|| format!("creating {}", files.display()))?;
    let mut programs = Vec::new();
    for program in PROGRAMS {
        let (from, to) = (built.join(program), files.join(program));
        fs::copy(&from, &to)
            .with_context(|| format!("copying {} to {}", from.display(), to.display()))?;
        let bytes = fs::read(&to).with_context(|| format!("reading {}", to.display()))?;
        programs.push((program, bytes));
    }
    let sums = sums_of(
        programs
            .iter()
            .map(|(name, bytes)| (*name, bytes.as_slice())),
    );
    let path = files.join(SUMS);
    fs::write(&path, sums).with_context(|| format!("writing {}", path.display()))?;
    let to = files.join(INSTALLER);
    fs::copy(installer, &to)
        .with_context(|| format!("copying {} to {}", installer.display(), to.display()))?;
    Ok(())
}

/// Returns the text of SHA256SUMS for `files`, each a name and its bytes: a line
/// `<sha-256>  <name>` for each, in the order of the names, as `shasum -a 256
/// --check` reads it.
fn sums_of<'a>(files: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> String {
    let sums: BTreeMap<&str, String> = files
        .into_iter()
        .map(|(name, bytes)| (name, sha256_hex(bytes)))
        .collect();
    sums.iter().fold(String::new(), |mut text, (name, sum)| {
        // Writing to a String cannot fail.
        let _ = writeln!(text, "{sum}  {name}");
        text
    })
}

/// Checks each file in `files` that `sums`, the text of SHA256SUMS, names against
/// its SHA-256, and that it names each program of a release and nothing else.
///
/// # Errors
///
/// Returns an error naming the line that is no checksum, the file that cannot be
/// read or does not match, or the programs that are missing.
fn check(files: &Path, sums: &str) -> Result<()> {
    let mut named = Vec::new();
    for line in sums.lines() {
        let (sum, name) = line
            .split_once("  ")
            .with_context(|| format!("{SUMS} has a line that is no `<sha-256>  <name>`: {line}"))?;
        let path = files.join(name);
        let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        let found = sha256_hex(&bytes);
        ensure!(
            found.eq_ignore_ascii_case(sum),
            "{} has the SHA-256 {found}, and {SUMS} says {sum}",
            path.display()
        );
        named.push(name);
    }
    named.sort_unstable();
    ensure!(
        named == PROGRAMS,
        "{SUMS} names {}, and a release has {}",
        named.join(", "),
        PROGRAMS.join(", ")
    );
    Ok(())
}

/// Returns whether `line`, what the engine prints for `--version`, names the
/// release and the commit that its build was told (srd023-the-run R1.8).
fn names(line: &str, release: Option<&Release>, commit: Option<&str>) -> bool {
    let version = match release {
        Some(release) => line.starts_with(&format!("{ENGINE} version {} (", release.version)),
        None => line.starts_with(&format!("{ENGINE} version ")) && line.contains(NO_RELEASE),
    };
    let commit = match commit {
        Some(commit) => line.ends_with(&format!("commit {commit})")),
        None => line.ends_with(NO_COMMIT),
    };
    version && commit
}

/// Returns the text of the GitHub release of `release`: what it holds, how it is
/// installed, and what the installer does (decision 17).
fn notes(release: &Release) -> String {
    let Release { tag, version } = release;
    format!(
        "caramel-oxide {version}, the Rust engine of Loom, for macOS on arm64.

The release holds four files: `{ENGINE}`, the engine; `{CHOOSER}`, the program that \
chooses the engine for a word; `{SUMS}`, with the SHA-256 of each of the two; and \
`{INSTALLER}`, the installer.

Install it with:

```sh
gh api \"repos/{REPOSITORY}/contents/{INSTALLER}?ref={tag}\" -H \"Accept: application/vnd.github.raw\" | sh -s -- {tag}
```

Or download `{INSTALLER}` from this release and run `sh {INSTALLER} {tag}`.

The installer checks both programs against `{SUMS}` before it writes anything. It \
writes under `~/.local` alone. It keeps a Go engine that it finds there as \
`air-apparent`. `spec-corpus` stays air-apparent's, and air-apparent's installer \
gives it.
"
    )
}

/// Returns gh's command that makes the GitHub release of `release`'s tag, which
/// must be on GitHub, with the four files in `files`.
fn publish_command(release: &Release, files: &Path) -> Command {
    let mut gh = Command::new("gh");
    gh.args(["release", "create", &release.tag, "--repo", REPOSITORY])
        .args(["--verify-tag", "--title", &release.tag])
        .arg("--notes")
        .arg(notes(release))
        .args(FILES.map(|name| files.join(name)));
    gh
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::ffi::OsStr;
    use std::path::PathBuf;

    use tempfile::TempDir;

    const TAG: &str = "caramel-oxide/v0.20261206.0";
    const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

    fn release() -> Release {
        Release::from_tag(TAG).expect("a tag of a release")
    }

    /// Returns what a command runs, its arguments as text.
    fn arguments(command: &Command) -> Vec<String> {
        let arguments = command.get_args().map(OsStr::to_string_lossy);
        arguments.map(String::from).collect()
    }

    /// Returns what a command sets `variable` to.
    fn set<'a>(command: &'a Command, variable: &str) -> Option<&'a OsStr> {
        let mut envs = command.get_envs();
        envs.find(|(name, _)| *name == variable)
            .and_then(|(_, value)| value)
    }

    #[test]
    fn a_release_is_built_on_macos_on_arm64_alone() {
        refuse_other_host("macos", "aarch64").expect("the host of a release");
        for (os, arch) in [
            ("macos", "x86_64"),
            ("linux", "aarch64"),
            ("linux", "x86_64"),
        ] {
            let error = refuse_other_host(os, arch).expect_err("no host of a release");
            let message = error.to_string();
            assert!(message.contains("macOS on arm64"), "{message}");
            assert!(message.contains(&format!("{os} on {arch}")), "{message}");
        }
    }

    #[test]
    fn the_tag_at_head_names_the_release() {
        assert_eq!(release_of("").expect("no tag"), None);
        assert_eq!(release_of("\n").expect("no tag"), None);
        let one = release_of(&format!("{TAG}\n")).expect("one tag");
        let want = Release {
            tag: TAG.to_owned(),
            version: "0.20261206.0".to_owned(),
        };
        assert_eq!(one, Some(want));
    }

    #[test]
    fn two_tags_at_head_are_refused_by_name() {
        let other = "caramel-oxide/v0.20261206.1";
        let error = release_of(&format!("{TAG}\n{other}\n")).expect_err("two tags");
        let message = error.to_string();
        assert!(
            message.contains(TAG) && message.contains(other),
            "{message}"
        );
    }

    #[test]
    fn a_tag_with_a_version_of_another_scheme_is_refused() {
        for tag in [
            "caramel-oxide/v1.0.0",
            "caramel-oxide/v0.1.0",
            "caramel-oxide/v0.20261306.0",
            "caramel-oxide/v0.20261200.0",
            "caramel-oxide/v0.2026126.0",
            "caramel-oxide/v0.20261206.01",
            "caramel-oxide/v0.20261206",
            "caramel-oxide/v0.20261206.0.1",
            "caramel-oxide/v0.20261206.x",
            "caramel-oxide/vlatest",
        ] {
            let error = release_of(tag).expect_err(tag);
            assert!(error.to_string().contains("0.YYYYMMDD.N"), "{tag}: {error}");
        }
        for version in ["0.20261206.0", "0.20261231.12", "0.20260101.9"] {
            assert!(is_date_version(version), "{version}");
        }
    }

    #[test]
    fn a_checkout_names_its_tag_and_its_commit_when_it_is_unchanged() {
        let directory = TempDir::new().expect("a temporary directory");
        let checkout = directory.path();
        git::fixture(checkout, &["init", "--quiet"]);
        fs::write(checkout.join("file"), "one").expect("written");
        git::fixture(checkout, &["add", "file"]);
        git::fixture(checkout, &["commit", "--quiet", "-m", "one"]);
        assert_eq!(tagged(checkout).expect("git runs"), None);
        git::fixture(checkout, &["tag", "caramel-oxide-chooser/v1"]);
        git::fixture(checkout, &["tag", TAG]);
        assert_eq!(tagged(checkout).expect("git runs"), Some(release()));
        let head = git::run(checkout, &["rev-parse", "HEAD"]).expect("git runs");
        let head = String::from_utf8(head).expect("a name is UTF-8");
        let commit = unchanged_commit(checkout).expect("git runs");
        assert_eq!(commit.as_deref(), Some(head.trim()));
        fs::write(checkout.join("file"), "two").expect("written");
        assert_eq!(unchanged_commit(checkout).expect("git runs"), None);
    }

    #[test]
    fn a_release_is_published_from_its_tag_in_an_unchanged_checkout_alone() {
        let error = publishable(None, Some(HEAD)).expect_err("no tag");
        assert!(
            error.to_string().contains("no tag caramel-oxide/v*"),
            "{error}"
        );
        let error = publishable(Some(release()), None).expect_err("a changed checkout");
        assert!(error.to_string().contains("is changed"), "{error}");
        let release = publishable(Some(release()), Some(HEAD)).expect("publishable");
        assert_eq!(release.tag, TAG);
    }

    #[test]
    fn a_tag_with_a_release_already_is_told_from_one_without_and_from_a_failure() {
        assert!(viewed(TAG, true, "").expect("gh found it"));
        let none = format!("{NO_SUCH_RELEASE}\n");
        assert!(!viewed(TAG, false, &none).expect("gh found none"));
        let error = viewed(TAG, false, "HTTP 401: Bad credentials\n").expect_err("a failure");
        assert!(error.to_string().contains("Bad credentials"), "{error}");
    }

    #[test]
    fn the_build_is_told_the_release_and_the_commit_or_none() {
        let (root, target) = (Path::new("root"), Path::new("root/target"));
        let release = release();
        let cargo = build_command(root, target, Some(&release), Some(HEAD));
        assert_eq!(cargo.get_program(), "cargo");
        let want = "build --release --locked --target-dir root/target --package caramel-oxide-cli \
                    --bin caramel-oxide --package caramel-oxide-chooser --bin caramel-oxide-chooser";
        assert_eq!(arguments(&cargo).join(" "), want);
        assert_eq!(cargo.get_current_dir(), Some(root));
        assert_eq!(
            set(&cargo, RELEASE_VARIABLE),
            Some(OsStr::new("0.20261206.0"))
        );
        assert_eq!(set(&cargo, COMMIT_VARIABLE), Some(OsStr::new(HEAD)));

        let cargo = build_command(root, target, None, None);
        assert_eq!(set(&cargo, RELEASE_VARIABLE), Some(OsStr::new("")));
        assert_eq!(set(&cargo, COMMIT_VARIABLE), Some(OsStr::new("")));
    }

    #[test]
    fn sha256sums_lists_each_file_by_name_with_its_sha_256() {
        let sums = sums_of([("b", &b"abc"[..]), ("a", &b""[..])]);
        let want = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  a\n\
                    ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  b\n";
        assert_eq!(sums, want);
    }

    /// Lays down what a build makes, the two programs, and an installer, in a
    /// directory of their own.
    fn built() -> (TempDir, PathBuf, PathBuf) {
        let directory = TempDir::new().expect("a temporary directory");
        let built = directory.path().join("release");
        fs::create_dir(&built).expect("made");
        for program in PROGRAMS {
            fs::write(built.join(program), format!("#!/bin/sh\necho {program}\n"))
                .expect("written");
        }
        let installer = directory.path().join(INSTALLER);
        fs::write(&installer, "#!/bin/sh\n").expect("written");
        (directory, built, installer)
    }

    #[test]
    fn the_task_lays_out_both_programs_and_their_checksums_match() {
        let (directory, built, installer) = built();
        let files = directory.path().join(LAID_OUT);
        fs::create_dir(&files).expect("made");
        fs::write(files.join("stale"), "of an earlier build").expect("written");
        lay_out(&files, &built, &installer).expect("laid out");

        let mut laid_out: Vec<String> = fs::read_dir(&files)
            .expect("listed")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        laid_out.sort_unstable();
        let mut want = FILES.map(str::to_owned).to_vec();
        want.sort_unstable();
        assert_eq!(laid_out, want, "the four files, and nothing of before");
        for name in FILES.iter().filter(|name| **name != SUMS) {
            let copied = fs::read(files.join(name)).expect("read");
            let source = if *name == INSTALLER {
                installer.clone()
            } else {
                built.join(name)
            };
            assert_eq!(copied, fs::read(source).expect("read"), "{name}");
        }
        let sums = fs::read_to_string(files.join(SUMS)).expect("read");
        assert_eq!(sums.lines().count(), 2, "{sums}");
        check(&files, &sums).expect("the files match their checksums");
    }

    #[test]
    fn a_changed_or_missing_program_fails_the_check() {
        let (directory, built, installer) = built();
        let files = directory.path().join(LAID_OUT);
        lay_out(&files, &built, &installer).expect("laid out");
        let sums = fs::read_to_string(files.join(SUMS)).expect("read");

        fs::write(files.join(CHOOSER), "changed").expect("written");
        let error = check(&files, &sums).expect_err("a changed program");
        let message = error.to_string();
        assert!(
            message.contains(CHOOSER) && message.contains("SHA-256"),
            "{message}"
        );

        lay_out(&files, &built, &installer).expect("laid out");
        let one = format!("{}\n", sums.lines().next().expect("a line"));
        let error = check(&files, &one).expect_err("a program that is not named");
        assert!(error.to_string().contains(CHOOSER), "{error}");

        fs::remove_file(files.join(ENGINE)).expect("removed");
        let error = check(&files, &sums).expect_err("a missing program");
        assert!(error.to_string().contains(ENGINE), "{error}");

        let error = check(&files, "nothing\n").expect_err("no checksum");
        assert!(error.to_string().contains("nothing"), "{error}");
    }

    #[test]
    fn the_engine_names_the_release_and_the_commit_that_it_was_built_with() {
        let release = release();
        let cases = [
            (
                Some(&release),
                Some(HEAD),
                format!("caramel-oxide version 0.20261206.0 (commit {HEAD})"),
            ),
            (
                Some(&release),
                None,
                "caramel-oxide version 0.20261206.0 (build of no named commit)".to_owned(),
            ),
            (
                None,
                Some(HEAD),
                format!("caramel-oxide version 0.1.0 (no release, commit {HEAD})"),
            ),
            (
                None,
                None,
                "caramel-oxide version 0.1.0 (no release, build of no named commit)".to_owned(),
            ),
        ];
        for (release, commit, line) in &cases {
            assert!(names(line, *release, *commit), "{line}");
            for (other, _, _) in &cases {
                if other != release {
                    assert!(!names(line, *other, *commit), "{line}: {other:?}");
                }
            }
            for other in [Some("fedcba9"), None] {
                if other != *commit {
                    assert!(!names(line, *release, other), "{line}: {other:?}");
                }
            }
        }
    }

    #[test]
    fn the_notes_say_what_the_release_holds_and_how_it_is_installed() {
        let notes = notes(&release());
        for said in [
            "caramel-oxide 0.20261206.0",
            "macOS on arm64",
            "`caramel-oxide`, the engine",
            "`caramel-oxide-chooser`",
            "`SHA256SUMS`",
            "gh api \"repos/mesh-intelligence/caramel-oxide/contents/install.sh\
             ?ref=caramel-oxide/v0.20261206.0\" \
             -H \"Accept: application/vnd.github.raw\" | sh -s -- caramel-oxide/v0.20261206.0",
            "`sh install.sh caramel-oxide/v0.20261206.0`",
            "`~/.local` alone",
            "as `air-apparent`",
            "`spec-corpus` stays air-apparent's",
        ] {
            assert!(notes.contains(said), "{said}: {notes}");
        }
    }

    #[test]
    fn the_github_release_is_made_of_the_tag_with_the_four_files() {
        let release = release();
        let gh = publish_command(&release, Path::new("files"));
        assert_eq!(gh.get_program(), "gh");
        let mut want: Vec<String> = [
            "release",
            "create",
            TAG,
            "--repo",
            REPOSITORY,
            "--verify-tag",
            "--title",
            TAG,
            "--notes",
        ]
        .map(str::to_owned)
        .to_vec();
        want.push(notes(&release));
        want.extend(FILES.map(|name| format!("files/{name}")));
        assert_eq!(arguments(&gh), want);
    }
}

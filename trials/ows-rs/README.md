# The ows-rs trial

tpm's epic ep003-ows-rs-trial asks whether [ows-rs](https://github.com/dinosath/ows-rs), embedded unchanged, can run the program's workflow documents. This crate is the trial's runner. It is no part of caramel-oxide's engine, and neither uses the other.

**Do not run cargo on this crate on the host.** `ows-rs` and the crates under it are outside code, and their build scripts and procedural macros run wherever they are built. `trial.sh` fetches, builds, and runs them in a container that holds no credential, and `in-container.sh` refuses the command when anything is in the container's environment or mounts that it does not expect. The repository's workspace excludes this directory, so `cargo xtask ci` neither fetches nor builds any of it.

## What to run

```bash
trials/ows-rs/trial.sh test
```

Fetches the crates, checks the formatting and the lints, and runs the tests. Only the fetch has the network, and it runs none of what it fetched. A Docker volume, `ows-trial-cache`, keeps what was fetched and built.

```bash
trials/ows-rs/trial.sh verify
```

Shows that the checkout of `ows-rs` is the commit its author published, 3e62718bb250fe4b34f944f6337f385daf74bc5c, with no file changed, and that the container's check finds a planted credential.

`trial.sh cargo ...` runs another cargo command without the network, and `trial.sh lock ...` one that may change `Cargo.lock`.

## The command

```
ows-trial run <document> --input <file> --store <file> [--allow-host <host>]...
```

It runs a workflow document of DSL 1.0.3 to its end and prints the workflow's output as JSON. If the store, a SQLite file, holds an unfinished run of the document, it resumes that run with the input it was started with and starts no other. A document may call only the hosts the command allows.

It leaves with 0 when the workflow completed, with 1 and the workflow's error as JSON on standard error when it failed, and with 2 when the run could not start.

## What is here

- `documents/`: the workflow documents.
- `src/runner.rs`: the runtime, its store, and the start and resume of a run.
- `src/store.rs`: the SQLite store of `ows-rs`, with the id of each new run announced.
- `tests/one_host.rs`: the command over documents on one host.
- `tests/facts.rs`: `ows-rs` itself, one test for each fact the trial read in its source.
- `NOTES.md`: what each fact was found to be when run.

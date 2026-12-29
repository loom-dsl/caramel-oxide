# caramel-oxide

A state machine engine for agentic loops: it interprets a declarative transition table, enforces scoped toolsets per state, and classifies how each run converged.

caramel-oxide is the program's Rust engine for Loom 2.0 and later. The program names its Loom engines after invented popcorn flavours, listed in mesh-intelligence/loom-specification; this one was written as agent-machine and renamed loom-engine and then caramel before it took its flavour.

## Why this exists

Every agent runs the same loop — observe, decide, act, validate — and when that loop is imperative code, the control flow scatters across callbacks and conditionals that branch on every tool outcome, including outcomes from a language model. A reviewer cannot trace all the paths, and changing the agent's behaviour means changing code. This engine makes the control flow data: a YAML transition table maps each (state, signal) pair to a next state and a tool, and a fixed engine interprets it. Before the first transition the engine proves the table is complete — every referenced tool resolves, every signal a tool can emit is handled in every state that dispatches it, every terminal state is reachable — so an unhandled signal is a load-time error rather than a dead end discovered in production.

The second reason is an experiment. Specification-driven development claims specifications are the source of truth and code serves them, but the claim is rarely tested, because implementers write code while looking at earlier code. These specifications are written to be complete enough that a coding agent produces the implementation from them alone. [Spindle](https://github.com/mesh-intelligence/coding-agent-demo/tree/archive/spindle), the Go engine they came from (parked on coding-agent-demo's archive/spindle branch), is the control: both engines run the same machine definitions, and their transition sequences are compared. A release that cannot be built from its specification is recorded as a specification defect and repaired.

## Architecture

```mermaid
graph TD
    subgraph artifacts["YAML artifacts"]
        M[machine.yaml<br/>transition table]
        P[profile.yaml<br/>tool declarations]
    end

    subgraph crate["caramel-oxide crate"]
        E[engine<br/>composition root]
        MA[machine<br/>Machine, ValidatedMachine]
        R[registry<br/>name to tool]
        V[validator<br/>load-time checks]
        D[dispatcher<br/>fixed loop, builders, manifest]
        T[tools<br/>Tool trait, exec, file, boundary]
        C[classifier<br/>convergence type]
        TR[tracer<br/>OTel spans]
        CP[checkpoint<br/>save, resume]
    end

    M --> MA
    P --> R
    E --> MA
    E --> R
    E --> V
    E --> D
    V -->|ValidatedMachine| D
    D --> T
    D --> TR
    D --> CP
    D -->|Execution| C

    style V fill:#e8e8e8
    style D fill:#e8e8e8
```

The Validator consumes a `Machine` and returns a `ValidatedMachine`, and the dispatch loop accepts only the latter. Dispatching an unvalidated machine does not compile, so the load-time guarantee is enforced by the type system rather than by a convention a caller can forget.

## Scope and status

The checker for Loom 2.0 and the engine exist, and the program `caramel-oxide` runs every word of a sprint-weaver release ([Run a word](#run-a-word)). sdlc-manager was renamed sprint-weaver on 2026-12-05, and this repository runs sprint-weaver/v0.20261205.0. The specifications are the features ft001-the-verdict to ft006-the-served-endpoint under ep001-loom-2-engine and the SRDs that state them, srd018-the-verdict, srd023-the-run, and srd024-the-tool-kinds; srd001-subsystem holds the Loom 2.0 requirements still to plan. The spindle-era SRDs, use cases, and test suites left on 2026-12-05 (caramel-oxide#307), and ep003-runs-sdlc-manager-words records what replaced each SRD.

## How this gets built

Each release is specified end to end before any Rust is written. A software requirements document states numbered requirements and acceptance criteria; a use case describes one end-to-end path through the system and traces its success criteria to those acceptance criteria; a test suite states inputs and expected outputs for every case and traces back to both. Only then does implementation start, and it works from those documents rather than from the reference engine's source.

The chain is checkable in both directions. Every requirement item appears in at least one acceptance criterion, every use-case touchpoint that cites a requirements document names the requirement groups it exercises, and every test case traces to an acceptance criterion or success criterion that exists. Where a document and its source disagreed during the port, the disagreement was recorded rather than smoothed over.

Differential testing closes the loop. Given the same machine definition and inputs, this engine and the Go engine must produce the same sequence of (state, tool, signal) transitions and the same convergence type. Divergence is either a defect in one engine or an ambiguity the specification permitted both readings of, and both are findings.

## Repository layout

```
docs/
  VISION.md              goals, success criteria, non-goals
  ARCHITECTURE.md        components, interfaces, design decisions
  SPECIFICATIONS.md      traceability index across every artifact
  road-map.yaml          releases and the specifications each holds
  constitutions/         design.md for the documents, and the Rust style and testing rules
  engineering/           practices above the code and architecture
  specs/
    epics/, features/, stories/  the planning hierarchy, and the tracer use cases
    software-requirements/  numbered requirements per component
    test-suites/            the fixture sweep's inputs and expected outputs
crates/
  caramel-oxide/         the core crate, no I/O, builds for wasm32: syntax, model, check, and engine
    tests/loom-specification/  Loom v2.0/ vendored at loom-specification/v2.0.0, and its pin
  caramel-oxide-cli/     `caramel check`: loads the named paths, prints findings as text or JSON Lines; `caramel run --script`: runs a profile from scripted results; `caramel-oxide`: runs a word with agent-kernel's flags
  caramel-oxide-host/    performs the effects the core asks for, from the first to the run's end: an exec tool or a child as a process, a REST tool as a request over HTTP
  caramel-oxide-test-support/  what the tests share: the loading exchange they drive, a stand-in HTTP server, and xtask's stand-in model; a dev-dependency only
  caramel-oxide-wasm-smoke/  calls the core's checker and engine from a wasm32-wasip1 build under wasmtime
chooser/                 the choosing program `caramel-oxide-chooser`: as `agent-kernel` it starts caramel-oxide for a word of a repository on its list and `air-apparent` for any other, and under its own name it moves a repository onto the list and back
xtask/                   build automation: ci, advisories, vendor-spec, spec-pin, compare, release
install.sh               the installer of a release, in POSIX sh (see Install)
```

## Technology choices

Rust, because sum types make the signal taxonomy and the four convergence types exhaustive: adding a variant fails compilation at every match rather than falling through a default branch. Ownership removes the aliasing bugs a concurrent dispatcher would otherwise carry, and the absence of a runtime lets a consuming binary embed the library without inheriting a scheduler.

Tokio in the host crate alone, because the core performs no I/O: the engine returns effects, and the host performs them and resumes it. The rest of the stack and the reasoning behind each choice is in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#technology-choices).

## Build and test

What builds today is the core crate's syntax, model, check, and engine components, the host for every kind of tool that a word uses, the commands `caramel check` and `caramel run --script`, the program `caramel-oxide`, and the build automation.

Before the first build, install:
- rustup. rust-toolchain.toml pins the toolchain and names the wasm32-unknown-unknown and wasm32-wasip1 targets, which rustup installs on first use.
- [wasmtime](https://wasmtime.dev), on PATH. The wasm32 smoke stage runs the core's checker under it: `brew install wasmtime`, or `curl https://wasmtime.dev/install.sh -sSf | bash`. `cargo xtask ci` fails at that stage, naming the install, when it is missing.
- [cargo-audit](https://github.com/rustsec/rustsec), on PATH: `cargo install cargo-audit`. The advisory stage runs it, and `cargo xtask ci` fails at that stage, naming the install, when it is missing.
- `spec-corpus`, `jv`, `yq`, and `gh`, on PATH. A test installs a build of caramel-oxide with install.sh in an empty home and runs the check word on it, which calls them, and the test fails naming the ones that are missing. `spec-corpus` comes from air-apparent's installer (see [Install](#install)), `jv` from `go install github.com/santhosh-tekuri/jsonschema/cmd/jv@v0.7.0`, as sprint-weaver's words say, and `brew install yq gh` gives the others. With `GH_TOKEN` set the word runs to `Done`, and without it the test holds that the word ran to its end and the corpus passed.

One command runs everything:

```bash
cargo xtask ci
```

That chains formatting, lints, the vendored specification's pin check, tests (the fixture sweep over all 203 of Loom 2.0.0's fixtures among them), the core crate's build for wasm32-unknown-unknown, the wasm32 smoke test under wasmtime, and a dependency advisory check, stopping at the first failure. The advisory stage runs cargo-audit against the RustSec database, and fails rather than skips when it is not installed, as the wasm32 smoke stage does without wasmtime. What it sets aside, nothing today, is in `.cargo/audit.toml`, with the reason. The corpus under docs/ is not xtask's to check: the program's check skill, sprint-weaver's, gates it, the traceability from requirements through use cases to test suites among its checks (GH-141). Individual checks stay plain cargo:

```bash
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The Loom specification the engine answers to is vendored, so the tests and the merge gate read it with no checkout beside this one. `cargo xtask vendor-spec` takes `v2.0/` from a loom-specification checkout, the one beside this repository unless `--checkout` names another, reading it with git at the pinned tag and never through its working tree, and writes `pin.yaml` with the repository, the tag, the commit, and each file's SHA-256. `cargo xtask spec-pin` checks the vendored files against that pin with no checkout at all.

`cargo xtask compare` runs sprint-weaver's own suite on two engines and says for each word of the release whether its runs do the same on both: the transitions, the report, the exit, and what a run sends to its model. It needs the sprint-weaver checkout beside this repository, its release installed in `~/.local/share/sprint-weaver`, Go with the suite's modules fetched, and the tools the words call, so it is no part of `cargo xtask ci`. It takes no credential, and the suite can reach no other machine while it runs. Without `--engine` it compares the `agent-kernel` on the PATH with the `caramel-oxide` that cargo built, so run `cargo build` first; with one program named twice it checks itself, and no word may differ. Where the program on the PATH is the choosing program of an [install](#install), it is no engine, and the command says that it takes the Go engine behind it, `air-apparent`. The table goes to standard output and to `target/compare.md`, and the exit status is 0 when nothing differs.

The model of a word with one is a script of the suite, which answers whatever it is asked, so two engines can take the same way and send it different messages. Therefore the command keeps each request. For the length of a run it points the word's binding, the file that names the provider, at a relay that passes every byte on, and then puts the file back. The requests are compared in order, each as the text it is, so another order of keys or another way to write a number is a difference too. The table names the first one, as `request 3: messages.4.content: ...`, and has the number of requests for each word. The command changes only a copy of the binding that a test made for itself outside any repository. With any other the requests are not kept, and the word counts as different, with the reason.

```bash
cargo xtask compare --engine "$(command -v agent-kernel)"   # agent-kernel twice
cargo xtask compare --word close --word merge               # these words alone
```

Some tests go through the same cases on caramel-oxide and on the Go engine, `air-apparent`, when that is on the PATH, and say so when it is not. The cases with native tool calls need one that has them, which v0.20261203.0 has not, and they name the one that they leave out. To test against another build, put a link to it with that name first on the PATH:

```bash
mkdir -p target/go-engine
ln -sf /path/to/agent-kernel target/go-engine/air-apparent
PATH="$PWD/target/go-engine:$PATH" cargo test --test ft004_the_declared_wire -- --nocapture
```

## Release

caramel-oxide is released for macOS on arm64 alone, with the tag `caramel-oxide/v0.YYYYMMDD.N` of the program's date scheme (docs/ARCHITECTURE.md, decision 17). Each tag needs the owner's yes. The release skill then runs the release gate at the commit, `cargo xtask ci` and `cargo xtask release`, which tpm's control/policy.yaml declares, and tags the commit when both pass.

`cargo xtask release` builds the engine and the choosing program with the version of the tag at HEAD, and with HEAD's commit when the checkout is unchanged. Without a tag the build is of no release, and says so. It puts four files in `target/release-files`: `caramel-oxide`, `caramel-oxide-chooser`, `SHA256SUMS` with the SHA-256 of each program, and `install.sh`. It reads them back against `SHA256SUMS`, and checks that the engine names the version that it was built with. On any other machine it refuses.

At the tag, in an unchanged checkout, one command more makes the GitHub release of the tag with the four files. It refuses a tag that has a release already.

```bash
cargo xtask release --publish
```

## Run a word

A word is one of sprint-weaver's profiles, and `caramel-oxide` runs it with the flags that `agent-kernel` takes. Build it:

```bash
cargo build --release -p caramel-oxide-cli
```

Write the word's request to a file, and run the word from this repository's root:

```bash
echo '{"name": "plan-vs-architecture"}' > target/request.json
target/release/caramel-oxide --profile .sprint-weaver/agents/backlog-guide/profile.yaml --core-root .sprint-weaver/agent-core --directory . --request target/request.json
```

The word's report goes to standard output, and everything about the run to standard error, which ends with the run's status and the machine's last state. The exit status is 0 for a run that succeeded, 2 for one that ended otherwise, and 1 when nothing ran: a wrong flag, a file that cannot be read, or a profile that the checker refuses. `--record <file>` writes the run's record as JSON Lines, and `--help` lists the other flags. SIGINT and SIGTERM cancel the run, with every process that its step started.

A word that calls GitHub sends its requests itself, with the credential in `GH_TOKEN`. Without one it sends nothing:

```bash
export GH_TOKEN="$(gh auth token)"
```

It trusts the certificates that the system trusts. `HTTP_PROXY`, `HTTPS_PROXY`, and `NO_PROXY` count as they do for other programs.

A step that runs another word starts this same program again, or the one that `--child-agent-binary` names. The word is refused before it runs when one of the words it would start is.

Some words start further words from a shell script, through the `agent-kernel` on the `PATH`. For those to run on caramel-oxide too, put a link of that name first on the `PATH`:

```bash
mkdir -p target/as-agent-kernel
ln -sf ../release/caramel-oxide target/as-agent-kernel/agent-kernel
PATH="$PWD/target/as-agent-kernel:$PATH" agent-kernel --version
```

The last command prints `caramel-oxide version` and the version, which shows that the link is the one that is found.

Every kind of tool that a word uses is built, so each of the 96 words of the release sprint-weaver/v0.20261205.0 runs. Nine of them have a model: design, draft, implement, plan, specify, sprint-end, status-report, status-rollup, and tasks. Such a word asks the model that its binding names, in `.sprint-weaver/agents/<word>/llm/default.yaml`, at the Ollama server of the same file, which is the one on this machine until you change it. The dialect of Ollama is the only one that the program has, and it sends no credential there.

Such a word tells its model to write each call of a tool as a text. With `native_tools: true` in the `config` of the binding, and a dialect that has `native_tools`, the request declares the tools and the model makes native calls. No word's binding has it on.

`caramel-oxide --version` names the release and the commit that the program was built from when the build was told them, in the variables `CARAMEL_OXIDE_RELEASE` and `CARAMEL_OXIDE_COMMIT` (`CARAMEL_OXIDE_COMMIT=$(git rev-parse HEAD) cargo build --release`). A build of a release prints `caramel-oxide version 0.YYYYMMDD.N (commit <commit>)`. A build that was told no release prints the crate's version, and its bracket begins with `no release, `: `caramel-oxide version 0.1.0 (no release, commit <commit>)`. A build that was told no commit says `build of no named commit` in place of the commit. The file of `--record` begins with one line that names the program in the same words, `{"type":"engine","version":"<the line of --version>"}`.

## Install

caramel-oxide is installed from a release, for macOS on arm64 alone. A release holds four files: the engine `caramel-oxide`, the choosing program `caramel-oxide-chooser`, `SHA256SUMS` with the SHA-256 of each of the two, and the installer `install.sh`. The installer needs no Rust, only what a Mac has, and gh, whose login reads this repository:

```bash
gh api repos/mesh-intelligence/caramel-oxide/contents/install.sh -H "Accept: application/vnd.github.raw" | sh
```

That takes the latest release. From a checkout, `sh install.sh [tag] [--prefix dir] [--url base]` takes the release that the tag names, installs under another directory than `~/.local`, or takes the files from a mirror through curl, with no gh. A mirror is laid out as GitHub's releases are: `<base>/download/<tag>/<file>`, and `<base>/latest/download/<file>` for the latest. Through the pipe, the arguments go after `sh -s --`:

```bash
sh install.sh caramel-oxide/v0.20261206.0
sh install.sh --prefix /tmp/loom --url file:///tmp/mirror
gh api repos/mesh-intelligence/caramel-oxide/contents/install.sh -H "Accept: application/vnd.github.raw" | sh -s -- caramel-oxide/v0.20261206.0
```

It checks both programs against `SHA256SUMS` before it writes anything, and stops when one does not match. It writes under the prefix alone. The install's directory, `~/.local/share/caramel-oxide`, holds the engine, the choosing program, `release` with the line that the engine prints for `--version`, the list `repositories.json`, and the log `starts.jsonl`. The download lies there too while the installer runs, and goes when it ends. What it puts in `~/.local/bin` depends on what it finds there:

| it finds | `agent-kernel` | `air-apparent` | `caramel-oxide-chooser` |
| --- | --- | --- | --- |
| no engine, and no earlier install | caramel-oxide itself | none | none |
| the Go engine as `agent-kernel` | the choosing program | that engine, moved there | the choosing program |
| the Go engine as `air-apparent`, or the choosing program or the list of an earlier install | the choosing program | as it was | the choosing program |
| the canary of the trial, with its directory `~/.local/share/caramel-oxide-canary` | the choosing program | the Go engine that the canary put aside | the choosing program |

Each name in `bin` is a file of its own and never a link, so an installer that writes over one of them changes no other. Over an earlier install or a canary it keeps the list and the log. Over a canary it moves both out of the canary's directory and takes that directory away, with the build of a commit and the canary's state. Where it puts the choosing program in place and finds no list, it writes an empty one. Anything else under the name `agent-kernel` stops it, and it writes nothing. At its end it says what `agent-kernel` is, whether `air-apparent` is there, how many repositories are on the list, whether `bin` is on the `PATH`, and where `spec-corpus` is.

`spec-corpus` stays air-apparent's, and so does the Go engine. air-apparent's installer gives both:

```bash
gh api repos/mesh-intelligence/air-apparent/contents/install.sh -H "Accept: application/vnd.github.raw" | sh
```

Until mesh-intelligence/air-apparent#1098, that installer writes the Go engine over `agent-kernel`, and every repository is back on the Go engine with no message. Run caramel-oxide's installer again after it: it moves that engine to `air-apparent`, puts the choosing program back, and keeps the list.

### The choosing program

Where the choosing program is `agent-kernel`, a skill and a word's script start it by that name as before. It looks at the Git remote `origin` of the directory that the word is over, and starts caramel-oxide for a repository on its list and `air-apparent` for any other. What a word starts runs on the word's engine. Under that name it has no arguments of its own and passes all of them to the engine. Where there is no `air-apparent`, it starts no engine for a repository that is not on the list, and its message names both ways out: put the repository on the list, or install the Go engine with air-apparent's installer and then run caramel-oxide's again.

Under its own name it takes the commands of a person, which took the place of the canary's and behave as they did. Move a repository to caramel-oxide by its checkout or a worktree of it, or several at once. The command first loads each word that the checkout vendors (`.sprint-weaver/agents/*/profile.yaml`) on the installed caramel-oxide, and runs none. A repository moves when all of them load. One with a word that does not load stays where it is, and the command names its words, moves the others, and ends with the exit status 1:

```bash
caramel-oxide-chooser move ../mesh-intelligence-defense
caramel-oxide-chooser move ../substack ../paperkit
```

Take a repository back to the Go engine, by its checkout or by its owner and name, or take all back. That is the way back when something goes wrong: nothing is checked for it, and the checkout need not be there:

```bash
caramel-oxide-chooser back ../substack
caramel-oxide-chooser back mesh-intelligence/substack
caramel-oxide-chooser back --all
```

Either holds from the next word on. A word that runs stays on its engine to the end, with all that it starts. The list is an array of names in JSON, such as `["mesh-intelligence/substack", "mesh-intelligence/tpm"]`, and where there is none, no repository is on it. With a list that does not read, the program starts no engine and names the file, unless the engine is named for the start, and `back --all` writes a new one.

See where it stands. The command names the release, the Go engine, and the repositories on the list, says which engine answers in a directory and why, and sums up the starts of each word: how many there were, how many did not exit with 0, how many a person sent to a named engine, and how long they took. `--help` lists the commands, and a command line that is none ends with the exit status 2.

```bash
caramel-oxide-chooser status --directory ../tpm
caramel-oxide-chooser status --since 2026-12-03T14:00:00Z    # count from there on
```

To get the other engine for one start, name it before the command. What the word starts runs on it too, and the log says that a person named it. `agent-kernel` names the Go engine as well, as it did before the Go engine had a name of its own:

```bash
AGENT_KERNEL_ENGINE=air-apparent agent-kernel --profile ...     # or caramel-oxide
```

An application that needs the Go engine starts it as `air-apparent`. It is the engine itself, with no choosing program before it: an `agent-kernel` that the application starts gets the engine that the directory of that start calls for.

The log has one line of JSON for each start: the time, the engine, caramel-oxide's release, what chose the engine (`repository`, `word`, or `person`), the profile, the directory, the exit status or the signal, and the milliseconds it took. It holds nothing of the request, the outputs, or the environment. A child that an engine starts by itself runs on the same engine and has no line. The program exits with 125 when the engine that it chose cannot start, and says why. It never takes the other one instead.

<!-- managed:begin: the init and onboard profiles write the text down to managed:end and refresh it on a rerun; write your own notes outside it -->
# Team subsystem repository

This repository belongs to a team in a program. Its Product Owner owns
the documents here. It holds the team's subsystem specification and the
lower part of the planning hierarchy: the team's epics, features, and
stories. The program's themes and initiatives, and the epics that span
teams, live in the program's system repository. This repository's
documents name those as their parents by URL.

## Getting started

Cloning this repository is the first step. To work in it, install agent-kernel, the engine, from loom-dsl/air-apparent, and the sdlc-workflows release this repository runs, from mesh-intelligence/sdlc-workflows; then get the program's other repositories and the skills. Both repositories are private, so GitHub's command line (gh) fetches each installer and each release, and its login must read both:

```bash
gh auth login
gh api repos/loom-dsl/air-apparent/contents/install.sh -H "Accept: application/vnd.github.raw" | sh
gh api repos/mesh-intelligence/sdlc-workflows/contents/install.sh -H "Accept: application/vnd.github.raw" | sh
agent-kernel --profile .sdlc-workflows/agents/setup/profile.yaml --core-root .sdlc-workflows/agent-core --directory .
```

In a CI job, or in a run whose HOME is not your own, gh has no login: skip `gh auth login` and set `GH_TOKEN` to a token that reads both repositories. Without it, gh reports a private release as "release not found".

agent-kernel installs in `~/.local/bin` unless `--prefix` names another directory, and that directory must be on your `PATH`; it never replaces an `agent` already there. sdlc-workflows's declarations install in `~/.local/share/sdlc-workflows`. Either installer takes a release's tag after `sh -s --` to install that release rather than the latest.

Then ask your coding agent to run the pop skill. With no issue named it lists what you can take; once you choose, it opens a worktree for the issue, and work continues there from the same session, on a remote host as on a local one.

## Read it in this order

1. docs/VISION.md: what this subsystem is for, and what it is not.
2. docs/specs/software-requirements/srd001-subsystem.md: what the subsystem must do.
3. docs/specs/epics/: the team's large bodies of work, each under a program initiative.
4. docs/specs/features/: optional capabilities inside an epic.
5. docs/specs/stories/: the Product Backlog, the stories the team finishes one sprint at a time.
6. docs/ARCHITECTURE.md: the subsystem's components and how they fit together.
7. docs/engineering/: how the subsystem is built, in the detail the architecture has no room for.
8. docs/road-map.yaml: the releases, and what each one proves.

Each folder under docs/specs/, and docs/engineering/, has a README that says what its documents are.

## The planning hierarchy

| Level | What it is | Timeframe | Owner | Parent | Lives in |
| --- | --- | --- | --- | --- | --- |
| Theme | A strategic area: the why | Months to years | Technical program manager | none | the system repository |
| Initiative | An outcome several teams deliver: the program's Product Goal | Several quarters | Technical program manager | a theme | the system repository |
| Epic | A large body of work under an initiative | One to three months | A Product Owner | an initiative | here when one team owns it |
| Feature (optional) | A capability inside an epic | Two to four sprints | The Product Owner | an epic | this repository |
| Story | The unit of value a team finishes in one sprint | One sprint | The Product Owner | a feature or an epic | this repository |

Each sprint the team gets a Sprint Goal issue. At Sprint Planning, the
team lists on it the stories it selected, ranked and sized in story
points. Progress rolls up from the points of done stories through the
parent links.

## The process

One release cycle, and the skill that serves each step:

1. Plan the next release, its items, and its dated period (the plan and plan-push skills).
2. File one Sprint Goal per team, citing the initiative items it serves (the tasks skill).
3. Draft the epics, features, stories, and requirements (the draft skill).
4. At Sprint Planning, choose the stories that fit the team's velocity (the plan skill).
5. Break each story into issues (the tasks skill).
6. Take, work, review, and merge each issue (the specify, pop, implement, and merge skills).
7. Release a version behind its gate.
8. Close the period against the Sprint Goals' ledgers (the sprint-end skill).

The Sprint Goal is the ledger: planned, evidence, met. The check skill is
the repository's check, the one CI runs.

Reviewers approve a branch with the approve skill and a release with the
peer-read skill; the release skill gates and tags an artifact. The status,
status-issues, and aggregate skills run the weekly status. The admit,
recur, comment, close, and labels skills keep issues in order on GitHub.
issue-file files any issue,
a recurring one included, and the model skills name a model-free profile
for each of their words, for an agent working without a model; doctor
repairs the drift the check skill reports.

What exists, what is being built, and what is planned is in
docs/architecture-status.md, which the architecture-status skill
regenerates: each ARCHITECTURE component actual as of the latest release,
in transition through the agreed documents that cite it in their
architecture item, or intended with no plan yet. ARCHITECTURE is the
intended state and each release tag the actual one, so the plan is the
difference between them, as the plan-vs-architecture guide of the
release docs/external-pins.yaml pins explains.

## Where to go next

- AGENTS.md: the skills that work on this repository, and the rules for changing it.
- docs/constitutions/design.md: the format every document here follows.
- The program's site, in the reports repository's site/ folder: the status, timeline, requirement history, and corpus as pages the forge renders, generated by the site skill, so a reader who knows no git can see what exists, what is being built and when it lands, and what is planned beyond.
<!-- managed:end -->

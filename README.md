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
canary/                  the program that has the name `agent-kernel` while the canary is on, and chooses the engine; it goes away when no repository is left on an old release of sdlc-manager
xtask/                   build automation: ci, advisories, vendor-spec, spec-pin, compare, canary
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

`cargo xtask compare` runs sprint-weaver's own suite on two engines and says for each word of the release whether its runs do the same on both: the transitions, the report, the exit, and what a run sends to its model. It needs the sprint-weaver checkout beside this repository, its release installed in `~/.local/share/sprint-weaver`, Go with the suite's modules fetched, and the tools the words call, so it is no part of `cargo xtask ci`. It takes no credential, and the suite can reach no other machine while it runs. Without `--engine` it compares the `agent-kernel` on the PATH with the `caramel-oxide` that cargo built, so run `cargo build` first; with one program named twice it checks itself, and no word may differ. While [the canary](#the-canary) is on, the program on the PATH is no engine, and the command says that it takes the Go engine behind it. The table goes to standard output and to `target/compare.md`, and the exit status is 0 when nothing differs.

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

## The canary

While the canary is on, the words of the repositories on a list run on `caramel-oxide`, and all others on `agent-kernel`, the Go engine. A skill and a word's script start `agent-kernel` by its name as before. A small program has that name then, looks at the Git remote `origin` of the directory that the word is over, and starts the engine for it. What a word starts runs on the word's engine.

Turn it on from a checkout that is at a commit of origin/main and unchanged. The command builds that commit, puts the Go engine's file aside, and gives its name to the program. With the canary on, it takes the new build:

```bash
git switch main && git pull --ff-only
cargo xtask canary on --commit "$(git rev-parse HEAD)"
```

Move a repository to `caramel-oxide` by its checkout or a worktree of it, or several at once. The command first loads each word that the checkout vendors (`.sprint-weaver/agents/*/profile.yaml`) on the `caramel-oxide` that is in place, and runs none. A repository moves when all of them load. One with a word that does not load stays where it is, and the command names its words, moves the others, and ends with the exit status 1:

```bash
cargo xtask canary move ../mesh-intelligence-defense
cargo xtask canary move ../substack ../paperkit
```

Take a repository back to the Go engine, by its checkout or by its owner and name, or take all back. Nothing is checked or built for it, and the checkout need not be there:

```bash
cargo xtask canary back ../substack
cargo xtask canary back mesh-intelligence/substack
cargo xtask canary back --all
```

Either holds from the next word on. A word that runs stays on its engine to the end, with all that it starts. The list is `repositories.json` beside the state, an array of names in JSON such as `["mesh-intelligence/substack", "mesh-intelligence/tpm"]`. Where there is no such file, mesh-intelligence/tpm is on the list alone. `on` and `off` leave it as it is. With a list that does not read, the program starts no engine and names the file, unless the engine is named for the start, and `back --all` writes a new one.

An application that needs the Go engine starts it by the name `air-apparent`. `on` puts that name beside `agent-kernel`, as a link to the Go engine that it put aside, and `off` takes it away. It is the engine itself, with no choosing program before it: an `agent-kernel` that the application starts gets the engine that the directory of that start calls for. A file of that name from elsewhere stays, and both commands say so. Do not copy another engine over the link, as `cp` would write it into the file that the words run from. Take the link away first.

See where it stands, at any time and from any checkout of this repository. The command names the build and the repositories on the list, says which engine answers in a directory and why, and sums up the starts of each word: how many there were, how many did not exit with 0, how many a person sent to a named engine, and how long they took.

```bash
cargo xtask canary status --directory ../tpm
cargo xtask canary status --since 2026-12-03T14:00:00Z    # count from there on
```

Turn it off. The Go engine's file is back as it was, with its time and its mode:

```bash
cargo xtask canary off
```

To get the other engine for one start, name it before the command. What the word starts runs on it too, and the log says that a person named it:

```bash
AGENT_KERNEL_ENGINE=agent-kernel agent-kernel --profile ...     # or caramel-oxide
```

When nothing builds, one `mv` goes back by hand. It takes away the file that the Go engine's words run from, so one that runs at that moment may not find it for its children, and `air-apparent` leads nowhere until `on` puts the engine aside again:

```bash
mv ~/.local/share/caramel-oxide-canary/agent-kernel ~/.local/bin/agent-kernel
```

An install of an air-apparent release puts the Go engine back under its name, and the canary is off with that. `status` says so, `on` puts that engine aside, and `off` leaves it in place.

Both engines, the state `canary.json`, the list `repositories.json`, and the log `starts.jsonl` lie in `~/.local/share/caramel-oxide-canary`, and stay there when the canary goes off. `--prefix` names another directory than `~/.local`. The log has one line of JSON for each start: the time, the engine and its version, what chose it (`repository`, `word`, or `person`), the profile, the directory, the exit status or the signal, and the milliseconds it took. It holds nothing of the request, the outputs, or the environment. A child that an engine starts by itself runs on the same engine and has no line.

The program exits with 125 when the engine that it chose cannot start, and says why. It never takes the other one instead.

<!-- managed:begin: the init and onboard profiles write the text down to managed:end and refresh it on a rerun; write your own notes outside it -->
# Team subsystem repository

This repository belongs to a team in a program. Its Product Owner owns
the documents here. It holds the team's subsystem specification and the
lower part of the planning hierarchy: the team's epics, features, and
stories. The program's themes and initiatives, and the epics that span
teams, live in the program's system repository. This repository's
documents name those as their parents by URL.

## Getting started

Cloning this repository is the first step. To work in it, install agent-kernel, the engine, from loom-dsl/air-apparent, and the sprint-weaver release this repository runs, from mesh-intelligence/sprint-weaver; then get the program's other repositories and the skills. Both repositories are private, so GitHub's command line (gh) fetches each installer and each release, and its login must read both:

```bash
gh auth login
gh api repos/loom-dsl/air-apparent/contents/install.sh -H "Accept: application/vnd.github.raw" | sh
gh api repos/mesh-intelligence/sprint-weaver/contents/install.sh -H "Accept: application/vnd.github.raw" | sh
agent-kernel --profile .sprint-weaver/agents/setup/profile.yaml --core-root .sprint-weaver/agent-core --directory .
```

In a CI job, or in a run whose HOME is not your own, gh has no login: skip `gh auth login` and set `GH_TOKEN` to a token that reads both repositories. Without it, gh reports a private release as "release not found".

agent-kernel installs in `~/.local/bin` unless `--prefix` names another directory, and that directory must be on your `PATH`; it never replaces an `agent` already there. sprint-weaver's declarations install in `~/.local/share/sprint-weaver`. Either installer takes a release's tag after `sh -s --` to install that release rather than the latest.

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

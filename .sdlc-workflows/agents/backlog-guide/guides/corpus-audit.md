<!-- Copyright (c) 2026 Nokia -->
<!-- SPDX-License-Identifier: BSD-3-Clause -->
# Corpus Audit

We audit every corpus of a repository with the specification-corpus audit
this repository ships: the corpus-audit profile, which runs the specification
critic on the stock agent-kernel. It is part of the corpus
gate (st013, eng06): the check runs it after the backlog check, and the
merge runs it, after the backlog check too, on each corpus a branch changes
(srd045 R6.8).

A corpus is a `docs/` directory that holds a Markdown corpus document: the
top-level one, and each one below the root, such as `applications/docs/`. A
`docs/` below `.git`, `.sdlc-workflows`, `worktrees`, `testdata`, `templates`,
`vendor`, `third_party`, or `node_modules` is none. Each corpus is gated
alone. Its own `corpus-charter.yaml` names the checks, and its references
resolve within it. A corpus below the root with no charter fails the audit;
a top-level `docs/` with none is skipped.

## Where things live

| What | Where |
|---|---|
| Checks that gate a corpus | the `corpus-charter.yaml` in its `docs/` |
| The agent | the stock agent-kernel on PATH, which runs the check, the corpus-audit profile, and the corpus-critic profile over each corpus |
| The critic | `sdlc-corpus` on PATH, which this release ships: a small Rust command, `read` and `critic`, that replaces air-apparent's spec-corpus (GH-588) |
| Format requirements this corpus derives from | `derived_from` entries in the SRDs, resolved against this repository |

The check builds nothing and downloads nothing: the critic is the command
`sdlc-corpus`, which the corpus-critic profile runs, and it resolves `derived_from` entries against the checkouts beside this one,
which the checkouts skill lays down. A program repository runs the same
profiles from the release it vendored in `.sdlc-workflows`.

The spec tool behind `mage fmt` and `mage specCheck` is this
repository's own (`magefiles/tooling/canonical`): it holds the tracking
database's YAML, `control/`, `status/`, and `docs/road-map.yaml`, to the
canonical form mage convert and mage markdown write, and builds nothing from a
release (GH-119). `mage markdownCheck` keeps the Markdown corpus.

## The reader and the critic

The command behind `corpus-read` and `corpus-critic` is `sdlc-corpus`, a
small Rust program under `tools/sdlc-corpus` in this repository (GH-588). It
replaces the checker this release used before (GH-588), so a program reads and
audits a corpus on a command the program owns, and its two subcommands are the
two the profiles run:

```bash
sdlc-corpus read docs/specs/software-requirements/srd001-system.md --directory .
sdlc-corpus critic --directory .
```

`read` prints one document's path, the tree its kind's declaration gives it,
and its size, as one line of JSON, in the envelope `sdlc-corpus` printed;
`critic` prints the report, with each finding under its `charter/check`
heading and the last line the count of SRDs, use cases, test suites,
machines, tool declarations, nodes, and edges. `corpus-view` caches each tree
under the checkout's git directory, keyed by the `sdlc-corpus` binary that
parsed it and not by what it says of its version: every release of it prints
a crate version that does not move, so a rebuilt or replaced binary
invalidates the cache and an upgrade never serves the old one's parses
(GH-609).
The exit status is the profiles' signals: 0 a read, or a critic with no error
finding; 3 no document at the path; 4 a path no corpus document is read from;
5 a document that does not parse; 6 a critic report with an error finding; 1
any other error.

The reader takes the semantic navigation tags of
[semantic-navigation.md](semantic-navigation.md) natively: `<!-- BOOK: ... -->`
and the rest, on a line of their own and outside a fence, are comments and no
finding, while an unknown or malformed lowercase marker still fails the
document. The critic runs the checks a corpus's `docs/corpus-charter.yaml`
names over the graph the format builds, and reads no network and no
other repository's checkout for its tools.

## Running the audit

The entry point is the check:

```bash
agent-kernel --profile .sdlc-workflows/agents/check/profile.yaml --core-root .sdlc-workflows/agent-core --directory .
```

It runs sdlc-workflows's backlog check, then the corpus audit as its child
over every corpus the repository holds, then holds `.sdlc-workflows` to its
manifest and runs the doctor dry. The repository's gate tests (gofmt, the
50-line skill limit, the hierarchy gate, the help pages, and the rest) are
code gates, not the audit: they run in the magefile tests,
`go test -tags mage -timeout=90m ./magefiles`, which with
`go test -timeout=90m ./...` are the merge checks tpm's
`control/policy.yaml` names for sdlc-workflows.

The corpus-audit profile runs alone too, over every corpus or the ones its
request names, such as `{"corpora": "applications/docs/"}`:

```bash
agent-kernel --profile .sdlc-workflows/agents/corpus-audit/profile.yaml --core-root .sdlc-workflows/agent-core --directory .
```

Its report starts with each corpus's verdict. The run exits zero and ends in
the `Passed` state when no check in any charter reports an error. A malformed SRD (an acceptance criterion tracing a
requirement item that does not exist, for example) fails at load with exit 2.
The audit is offline: every `derived_from` entry resolves through local
git calls against the checkouts beside this one.

The parent audit reads structured citations (traces, touchpoints,
`derived_from`). Citations written inside requirement prose, such as
"(srd010 R5)", are not checked by it; keep them resolvable by hand or with a
local check until the parent covers them.

## When the format changes

The format library, the audit, and this corpus are siblings at one tag
(GH-190): a format change and the corpus that satisfies it land in one
change, gated by this same audit. Program repositories move by taking a
release with the upgrade, which moves the pin in their
`docs/external-pins.yaml` and refreshes the constitution and the charter
where nobody has edited them (srd043 R4.2).

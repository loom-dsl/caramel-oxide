---
id: eng09-the-tree-audit
title: "The Tree Audit of caramel-oxide/v0.20261206.0"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: introduction -->
## Introduction

This is the audit that st043-the-tree-is-audited R1 and R2 ask for. It goes over the tree of caramel-oxide/v0.20261206.0, the first release, tagged on 2026-12-06, and lists each private repository, person, customer, and path on a machine that a file names, and each link that a reader without access cannot open (R1.1). It lists each file that comes from elsewhere with its licence (R1.2). For each kind it recommends to reword it here or to leave the file out of the copy (R1.3). The owner's decision on each kind is recorded below (R2.1). `status/` is left out of the copy, as in air-apparent's copy (in020 R3.4). What is to be reworded becomes an issue, and each is closed before st044-the-public-copy begins.

The audit goes over the tree of the release and not over its history, which the copy does not carry. It was made on 2026-12-08 over the 740 files the tag holds outside `.sprint-weaver/` and `status/`.

<!-- section: kind-1-mesh-intelligence -->
## Kind 1: the private organization `mesh-intelligence` — 97 files

The name `mesh-intelligence` appears in 97 files outside `.sprint-weaver/` and `status/`, 183 lines of them. It names the private GitHub organization that holds the program's repositories. The largest are:

| file | lines | what |
| --- | --- | --- |
| `crates/caramel-oxide/tests/rest_client/recorded.json` | 70 | REST fixture: every request target is `/repos/mesh-intelligence/caramel-oxide/...` |
| `chooser/src/repository.rs` | 37 | unit tests of URL parsing, all using `mesh-intelligence/tpm` as the example |
| `chooser/src/repositories.rs` | 3 | the default canary list inserts `mesh-intelligence/tpm` |
| `install.sh` | 4 | `REPOSITORY=mesh-intelligence/caramel-oxide`, the canary list, the air-apparent installer URL, a message |
| `chooser/src/commands/tests.rs` | 7 | integration tests that name `mesh-intelligence/tpm` |
| `README.md` | 11 | install commands, links, the canary list, the program's description |
| `docs/ARCHITECTURE.md` | 6 | links to `mesh-intelligence/tpm` corpus, the engine's place in the program |
| `docs/VISION.md` | 2 | the program's name and the specification's home |

The rest are in docs: epics, stories, SRDs, and engineering records that name `mesh-intelligence/` repositories throughout.

**Recommendation:** reword. In code and tests, replace `mesh-intelligence/tpm` and `mesh-intelligence/caramel-oxide` with generic names (`owner/repo`, `o/r`) — the recorded.json fixture already uses `o/r` in its output bodies. In `install.sh`, point the URLs at the public copy. In docs, refer to "the program" or "this repository" rather than naming the private organization. Each rewording is an issue.

**Owner's decision:** _pending_

<!-- section: kind-2-other-private-repositories -->
## Kind 2: other private repository names — 113 files

These private repository names appear in the tree:

| name | files | what it is |
| --- | --- | --- |
| `air-apparent` | 70 | the Go engine for Loom 2.0, private |
| `loom-specification` | 61 | the Loom specification repository, private |
| `sprint-weaver` | 63 | the scrum-master, private |
| `sdlc-manager` | 51 | sprint-weaver's former name, private |
| `kernel-of-truth` | 11 | an upstream repository, private |
| `writing-manager` | 10 | an application, private |
| `loom-examples` | 10 | the examples repository, private |
| `paperkit` | 3 | a document tool, private |
| `substack` | 3 | the Substack repository, private |
| `performance-optimization` | 2 | a token-measurement repository, private |
| `software-factory` | 2 | a prototype repository, private |
| `cohere-demo-data` | 2 | the data for the Cohere demo, private |

Most appear in docs that describe the program's work. `air-apparent` appears in the README and ARCHITECTURE as the Go engine's name, and in `install.sh` as the engine the installer puts beside caramel-oxide. `sprint-weaver` and `sdlc-manager` appear in docs and in the vendored tests that read `.sprint-weaver/`. `loom-specification` appears in the vendored test fixtures and in docs as the home of Loom 2.0.

**Recommendation:** reword in docs, with judgement. `air-apparent` is the Go engine's name in the program; in the public copy it can stay as a name without naming its repository, or be replaced with "the Go engine." `sprint-weaver` and `sdlc-manager` name the scrum-master; in the public copy they can be replaced with "the scrum master." `loom-specification` names the specification's home; in the public copy it can be replaced with "the Loom specification." The rest are named only in docs that describe the program's internal work; in the public copy those docs either omit the names or replace them with generic descriptions. Each rewording is an issue.

**Owner's decision:** _pending_

<!-- section: kind-3-cohere-demo-private -->
## Kind 3: the private repository `cohere-demo-private` — 13 files

The name `cohere-demo-private` appears in 13 files, all in docs: engineering records (eng05, eng06, eng08), epics (ep006, ep008), and stories (st041, st046 to st053). It names a private repository that holds the Cohere chatbot demo.

**Recommendation:** reword to "the chatbot example" or omit. The name reveals a private repository and its purpose. Each rewording is an issue.

**Owner's decision:** _pending_

<!-- section: kind-4-mesh-intelligence-defense -->
## Kind 4: the private repository `mesh-intelligence-defense` — 3 files

The name `mesh-intelligence-defense` appears in `README.md`, `eng05-two-engines-in-one-repository.md`, and `eng06-the-roll.md`. It names a private repository.

**Recommendation:** reword to "the defense repository" or omit. Each rewording is an issue.

**Owner's decision:** _pending_

<!-- section: kind-5-nokia -->
## Kind 5: `Nokia` and `Nokia-Bell-Labs` — 6 references in 5 files

| file | line | what |
| --- | --- | --- |
| `docs/constitutions/design.md` | 5 | copyright header `<!-- Copyright (c) 2026 Nokia -->` |
| `docs/external-pins.yaml` | 3 | `github.com/Nokia-Bell-Labs/declarative-agents: v0.20261121.0` |
| `docs/engineering/eng05-two-engines-in-one-repository.md` | 74 | "kernel-of-truth does not move. It changes by Nokia's releases alone." |
| `docs/specs/epics/ep006-every-repository-on-caramel-oxide.md` | 73 | same |
| `docs/specs/epics/ep009-the-engine-is-released.md` | 82 | same |

The name reveals the employer and the upstream's identity. The `external-pins.yaml` pin names a private fork's GitHub organization.

**Recommendation:** reword. The `design.md` copyright header should say "Petar Djukic" (the root LICENSE already does). The `external-pins.yaml` pin should be removed or reworded to name the public corpus format without naming Nokia. The prose references to "Nokia's releases" should say "the upstream's releases." Each rewording is an issue.

**Owner's decision:** _pending_

<!-- section: kind-6-cohere -->
## Kind 6: `Cohere` — 30 files

`Cohere` appears in engineering records (eng05, eng06, eng08), epics (ep006, ep008), and stories (st041, st045 to st053). It names a model provider whose chat dialect the engine implements and whose demo is one of the program's applications. Cohere is a public company; the references describe a model dialect, not a private relationship.

**Recommendation:** leave. `Cohere` is a public model provider, and the references are factual: a dialect name, a provider's API. The private relationship is in the repository name `cohere-demo-private` (Kind 3), not in the word `Cohere`.

**Owner's decision:** _pending_

<!-- section: kind-7-petar-djukic -->
## Kind 7: `petar-djukic` — 3 files

The GitHub account `petar-djukic` appears in `eng05-two-engines-in-one-repository.md`, `ep006-every-repository-on-caramel-oxide.md`, and `ep009-the-engine-is-released.md`, each naming `petar-djukic/go-unix-utils`. The copyright "Petar Djukic" in the root LICENSE and in every file's SPDX header is the author's name and is appropriate for a public release.

**Recommendation:** reword the three references to "a separate program" or to the public repository's name. The copyright notices stay.

**Owner's decision:** _pending_

<!-- section: kind-8-machine-paths -->
## Kind 8: machine paths — 12 files

Paths like `~/.local`, `/tmp/`, `/home/`, and `/work/` appear in the README, install.sh, docs, and test code. `~/.local` is the standard install prefix, not a private path. `/tmp/` and `/home/` in test fixtures are generic. No file names a specific person's home directory or a specific machine.

**Recommendation:** leave. These are standard paths and test fixtures, not private information.

**Owner's decision:** _pending_

<!-- section: kind-9-unopenable-links -->
## Kind 9: unopenable GitHub links — 2 files

| file | links |
| --- | --- |
| `README.md` | `https://github.com/mesh-intelligence/coding-agent-demo/tree/archive/spindle`, `gh api repos/mesh-intelligence/caramel-oxide/...`, `gh api repos/mesh-intelligence/air-apparent/...`, `gh api repos/mesh-intelligence/sprint-weaver/...` |
| `docs/ARCHITECTURE.md` | `https://github.com/mesh-intelligence/tpm/blob/corpus/v0.17.0/docs/ARCHITECTURE.md#caramel_oxide`, `https://github.com/mesh-intelligence/tpm/blob/corpus/v0.17.0/docs/specs/software-requirements/srd070-loom-engine.md` |

A reader without access to the private organization cannot open these links.

**Recommendation:** reword. The install commands point to the public copy's URLs. The ARCHITECTURE links to `mesh-intelligence/tpm` are removed or replaced with self-contained descriptions. Each rewording is an issue.

**Owner's decision:** _pending_

<!-- section: files-from-elsewhere -->
## Files from elsewhere with their licences

`.sprint-weaver/` is vendored from sprint-weaver. It holds the vendored sprint-weaver release: agent-core, agent profiles, and tools. There is no `LICENSE` file in `.sprint-weaver/`. The sprint-weaver repository carries no licence yet (tpm's in020 R3.4). The licence does not allow a copy. 18 test files reference `.sprint-weaver/` — `crates/caramel-oxide/tests/vendored_words.rs` reads `.sprint-weaver/agents` and `.sprint-weaver/agent-core`, and 17 other test files in `chooser/`, `crates/caramel-oxide-cli/tests/`, and `crates/caramel-oxide/tests/` reference it in setup or assertions. In the public copy, where `.sprint-weaver/` is left out, these tests are skipped: the public copy's `cargo xtask ci` does not run them, or the test modules carry a `#[cfg]` gate that excludes them when `.sprint-weaver/` is absent. The gate and the skipped tests are an issue.

`crates/caramel-oxide/tests/loom-specification/v2.0/` is vendored from `mesh-intelligence/loom-specification` at tag `loom-specification/v2.0.0` (commit `00d15d1`). The pin file `pin.yaml` carries `SPDX-License-Identifier: MIT` and `Copyright (c) 2026 Petar Djukic`. There is no `LICENSE` file in the vendored `v2.0/` directory itself. The licence allows a copy. The copy should carry the MIT notice and the copyright line from the pin file. A `LICENSE` file should be added to the vendored directory in the public copy, or the pin file's notice is enough if the root `LICENSE` covers it.

`trials/` is not in this release. The story's problem statement mentions it, but it left the repository on 2026-12-05 (caramel-oxide#307). Nothing to audit.

`docs/external-pins.yaml` pins `github.com/Nokia-Bell-Labs/declarative-agents: v0.20261121.0` as the parent release of the corpus format. The file itself is MIT (the repository's own). The pin names a private repository. See Kind 5 for the recommendation on the name.

`docs/constitutions/design.md` line 5 carries `<!-- Copyright (c) 2026 Nokia -->`. The root LICENSE says `Copyright (c) 2026 Petar Djukic`. The constitution's header disagrees with the root licence. See Kind 5.

<!-- section: paths-left-out -->
## Paths left out of the copy

`status/` is the program's tracker, private. It is left out as in air-apparent's copy (in020 R3.4). `.sprint-weaver/` is vendored from sprint-weaver, which carries no licence. It is left out until sprint-weaver has one. `crates/caramel-oxide-cli/tests/ft003_the_first_real_tool/words.rs` line 27 reads `status/reports/2026-12-08-po-1.yaml`. Since `status/` is left out of the copy, this test reference is removed or the test is skipped in the public copy. The fix is an issue.

<!-- section: summary -->
## Summary of recommendations

| kind | count | recommendation |
| --- | --- | --- |
| 1. `mesh-intelligence` | 97 files | reword |
| 2. other private repo names | 113 files | reword with judgement |
| 3. `cohere-demo-private` | 13 files | reword |
| 4. `mesh-intelligence-defense` | 3 files | reword |
| 5. `Nokia` / `Nokia-Bell-Labs` | 5 files | reword |
| 6. `Cohere` | 30 files | leave |
| 7. `petar-djukic` | 3 files | reword (copyright notices stay) |
| 8. machine paths | 12 files | leave |
| 9. unopenable links | 2 files | reword |
| `.sprint-weaver/` | no licence | leave out of copy; skip its tests |
| `loom-specification/v2.0/` | MIT (pin file) | keep; add notice |
| `trials/` | not in release | nothing |
| `status/` | tracker | leave out of copy |
| ft003 test reading `status/` | 1 file | skip or remove reference |

<!-- section: the-owners-decision -->
## The owner's decision

Each kind above carries an _Owner's decision: pending_ line. The owner records their decision on each kind there: to reword, to leave, or to leave the file out. What is to be reworded becomes an issue in this repository, and each is closed before st044-the-public-copy begins.

<!-- field: references -->
## References

- st043-the-tree-is-audited (this repository)
- ep007-a-public-copy (this repository)
- in020-loom-dsl (mesh-intelligence/tpm)

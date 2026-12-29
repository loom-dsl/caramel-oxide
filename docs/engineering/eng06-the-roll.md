---
id: eng06-the-roll
title: "The Roll: the Members of the Program on caramel-oxide"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: introduction -->
## Introduction

On 2026-12-04 the words of sdlc-manager moved from `agent-kernel`, the Go engine, to caramel-oxide in 16 repositories of the program. mesh-intelligence/tpm had moved on the same day, as the trial (ep004-tpm-runs-on-caramel-oxide), so 17 members run on caramel-oxide. This is the record that st042-the-repositories-move R2.3 asks for. eng05-two-engines-in-one-repository has the order and the reasons for it. The owner said of the days between two groups, which it recommended: "we can move them all today".

| what | version |
| --- | --- |
| caramel-oxide | 0.1.0, built from commit 0c6a226 of this repository |
| the Go engine | v0.20261203.0, commit e0345dbf6577, under the name `air-apparent` |
| sdlc-manager | sdlc-manager/v0.20261204.1, vendored in each member |
| machine | macOS 27.2.1, arm64, the only one that the program's words run on |

<!-- section: the-members -->
## The members

The times are in UTC. Before a member came on the list, `cargo xtask canary move` loaded each of its 93 words on this build, and none was refused.

| group | member | moved at |
| --- | --- | --- |
| the trial | tpm | 2026-12-04 00:27 |
| 1 | mesh-intelligence-defense | 2026-12-04 17:10 |
| 2 | agentic-applications-book | 2026-12-04 17:10 |
| 2 | agentic-coding-book | 2026-12-04 17:10 |
| 2 | substack | 2026-12-04 17:10 |
| 2 | loom-specification | 2026-12-04 17:10 |
| 2 | cohere-demo-data | 2026-12-04 17:10 |
| 2 | tpm-reports | 2026-12-04 17:10 |
| 2 | performance-optimization | 2026-12-04 17:10 |
| 3 | paperkit | 2026-12-04 17:15 |
| 3 | software-factory | 2026-12-04 17:15 |
| 3 | caramel-oxide | 2026-12-04 17:15 |
| 4 | sdlc-manager | 2026-12-04 17:20 |
| 4 | air-apparent | 2026-12-04 17:20 |
| 5 | writing-manager | 2026-12-04 17:23 |
| 5 | cohere-demo-private | 2026-12-04 17:23 |
| 5 | examples | 2026-12-04 17:23 |

Each member has the same nine bindings for the words with a model, the ones that sdlc-manager ships, and each names Ollama. So no member waited for another dialect (st042 R1.1).

<!-- section: how-it-was-checked -->
## How it was checked

Five words that only read ran in each member twice: backlog-check, backlog-list, backlog-components, check, and issue-list. Before the move each ran on both engines, with the engine named for the start. After the move each ran on the Go engine by its name, and as a skill starts it, which then gave caramel-oxide. A group moved once the group before it had passed. The clock, the durations, and the names of temporary files were taken out, and the rest was compared as text, with the exit status.

All 80 pairs after the move were the same, and so were the pairs before it. The 80 starts after the move took 4 min 50 s on caramel-oxide and 4 min 49 s on the Go engine. Most of that is the commands that a word starts, and not the engine.

eng04-two-engines-over-a-release has the stronger comparison. There each of the 93 words of this release did the same on both engines, the ones that write among them. The runs here show that a member's own checkout, its documents, and its settings change nothing in that.

<!-- section: the-first-writes -->
## The first words that wrote

| member | what | how it ended |
| --- | --- | --- |
| caramel-oxide | the merge of #286, with `cargo xtask ci` | Done |
| examples | the merge of #76 | Done, in 3 min 33 s |
| caramel-oxide | issue-file and pop, for #288 | Done |
| sdlc-manager | the merge of #473 with eight more issues, whose checks are the longest of the program | Done, in 42 min 51 s, of which its tests took nearly all |

The first try of the merge in sdlc-manager was refused by its document check, since two criteria of one document had the same id. That was a fault of the branch.

<!-- section: the-faults -->
## The faults

No word did anything else on caramel-oxide than on the Go engine. The move had two effects beside the words, and both were mended on the same day:

| where | fault | settled |
| --- | --- | --- |
| caramel-oxide | nine tests run a case on both engines and start the Go engine as `agent-kernel`. Once this repository had moved, that name answered as caramel-oxide, so the tests compared nothing and passed | they take `air-apparent` (#286) |
| examples | issue-orchestrator starts its own child, work-issue, as `agent-kernel` in the folder of examples, and a check starts the orchestrator that way. eng05 had counted only the commands that a person types | they take `air-apparent`, and the target's words stay `agent-kernel` (mesh-intelligence/examples#76) |

<!-- section: what-stays -->
## What stays

kernel-of-truth and petar-djukic/go-unix-utils are not on the list, since both are on an old release of sdlc-manager with words that caramel-oxide refuses (eng05, The choosing program stays for the words). After the last move `agent-kernel` answered as the Go engine in both. The choosing program stays for them.

A new member that init or onboard makes is on the Go engine until `cargo xtask canary move` puts it on the list.

<!-- field: references -->
## References

- docs/specs/stories/st042-the-repositories-move.md
- docs/specs/stories/st041-two-engines-side-by-side.md
- docs/engineering/eng04-two-engines-over-a-release.md
- docs/engineering/eng05-two-engines-in-one-repository.md
- README.md (the commands that move a repository and take it back)

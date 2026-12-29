---
id: eng05-two-engines-in-one-repository
title: "Two Engines in One Repository: Who Starts Which, and Which Repository Moves First"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: introduction -->
## Introduction

With the roll, caramel-oxide takes the name `agent-kernel` and runs sprint-weaver's words in every member of the program (in004-loom-2-rust R3.4, ep006-every-repository-on-caramel-oxide). Three members also have applications of their own that need air-apparent's engine, whose program has the same name: writing-manager, cohere-demo-private, and examples. This document says how both engines live in one repository, and in which order the members move. Each has a recommendation. The owner agreed to both on 2026-12-04, and said of the order: "we can move them all today".

<!-- section: today -->
## Who starts an engine today

| who | which engine | how it is found |
| --- | --- | --- |
| a word of sprint-weaver, from a skill or from inside another word | `agent-kernel` | the first one on the `PATH` |
| tpm's words, during the trial | caramel-oxide | a small program named `agent-kernel` is first on the `PATH` and chooses by the repository |
| the applications of writing-manager and cohere-demo-private, and agent-architecture in examples | air-apparent's engine | the build makes the program from the Go module that the repository pins, at a path of its own |
| an application on Kubernetes | air-apparent's engine | the image of the release that the repository pins |
| a person or a declared check that types `agent-kernel` for an application, such as issue-orchestrator's checks and the slides of agent-architecture | `agent-kernel` | the first one on the `PATH` |

So only the last row meets the change of name in an application. An application's build and its deployment name their engine already.

caramel-oxide lacks parts of Loom 2.0 that these applications use: the application and the population statements, the served endpoints, and the dialects of providers other than Ollama. It is not planned to get them, because Loom 3.0 leaves them to the workflow (tpm's ARCHITECTURE decision 11).

<!-- section: the-choices -->
## The choices

| choice | what it means | what speaks against it |
| --- | --- | --- |
| 1. The `PATH` is for the words, and an application names its engine | `agent-kernel` on the `PATH` runs the words, on caramel-oxide once the repository has moved. The Go engine is installed as `air-apparent`, at the release the repository pins, and the commands of the last row above name it | a handful of commands and slides change |
| 2. The choosing program starts the applications too | `agent-kernel` picks an engine by repository, for words and applications alike | it would have to tell a word from an application by the path of the profile, and the same command then means another engine for another file |
| 3. The three repositories stay on the Go engine whole | nothing changes there | the words of the program run on two engines without end, and each sprint-weaver release must work on both |

The owner chose the first (docs/ARCHITECTURE.md decision 16). `agent-kernel` then always means a word, and the Go engine is started by its own name where an application needs the one on the `PATH`. Of the three repositories only examples has such commands.

issue-orchestrator is an application that starts a target's words as its children. It is started as `air-apparent`, and its children as `agent-kernel`, so the words of each target run on that target's engine. Started as `agent-kernel`, it would give its own engine to the words of its target, and one such as go-unix-utils has words that caramel-oxide refuses.

<!-- section: the-choosing-program -->
## The choosing program stays for the words

The repositories of the program are checkouts on one machine, and a word starts the first `agent-kernel` on its `PATH`. If that were caramel-oxide itself, every repository would move at the same moment, and none could go back alone. So the small program of the trial, which chooses the engine by the repository's origin, stays during the roll. It reads a list of the repositories whose words run on caramel-oxide. A move adds one to the list, after each of its words has loaded there, and going back takes it out (mesh-intelligence/caramel-oxide#282).

Two repositories stay on the Go engine after the roll, because they stay on old sdlc-manager releases. On 2026-12-04 both engines checked each of their words without running it (`--validate-config`, caramel-oxide bda9668 and agent-kernel v0.20261203.0):

| repository | sdlc-manager | words | the Go engine loads | caramel-oxide loads |
| --- | --- | --- | --- | --- |
| mesh-intelligence/kernel-of-truth | v0.2.4 | 74 | 74 | 50 |
| petar-djukic/go-unix-utils | v0.3.4 | 82 | 82 | 51 |
| mesh-intelligence/tpm, to compare | v0.20261204.1 | 93 | 93 | 93 |

`check`, `pop`, and `merge` are among the words that caramel-oxide refuses in both. The old words it does load were never compared, so they are no reason to run them there. The choosing program goes when neither repository is left on such a release. A Mac that has none of them has caramel-oxide as `agent-kernel` and no choosing program. sprint-weaver's image is a Linux one and keeps the Go engine, since the owner said on 2026-12-04 that Linux is not needed.

<!-- section: the-install -->
## How a machine gets the engines

From caramel-oxide's first release on, a machine gets the two engines by two installers, and no longer by a build of a checkout (st038-a-published-release, docs/ARCHITECTURE.md decision 17). air-apparent's installer gives the Go engine and `spec-corpus`, and caramel-oxide's installer gives caramel-oxide. Where caramel-oxide's installer finds the Go engine, as `agent-kernel` or as `air-apparent`, it keeps that engine as `air-apparent` and puts the choosing program on the `PATH` as `agent-kernel`, so each repository keeps the engine it had. Where it finds none, `agent-kernel` is caramel-oxide itself. It installs over a canary that `cargo xtask canary on` put in place, and keeps the list. A person then moves a repository onto the list and back with `caramel-oxide-chooser move` and `caramel-oxide-chooser back`, which take the place of `cargo xtask canary`.

The order of the two installers does not matter once air-apparent's installer gives the Go engine a name of its own and leaves `agent-kernel` in place (mesh-intelligence/air-apparent#1098, st038-a-published-release R3.3). Until then it writes the Go engine over `agent-kernel`, and every repository is back on the Go engine with no message. The next install of caramel-oxide moves that engine to `air-apparent` and puts the choosing program back, and each repository on the list is on caramel-oxide again.

<!-- section: the-order -->
## The order

From the repository where a fault costs least to the one where it costs most. The recommendation was a day between two groups. The owner moved all on 2026-12-04, so a word that only reads runs in each group before the next one moves.

1. mesh-intelligence-defense, as the first one. It holds documents alone, and each roll of sprint-weaver begins with it.
2. The other repositories with documents alone: the two books, substack, loom-specification, cohere-demo-data, tpm-reports, and performance-optimization.
3. The repositories with code and no Loom application: caramel-oxide, paperkit, and software-factory.
4. sprint-weaver and air-apparent. Their merges are the longest, and they are where the words and the Go engine are made.
5. writing-manager, cohere-demo-private, and examples, with the first choice above.

kernel-of-truth does not move. It changes by Nokia's releases alone. petar-djukic/go-unix-utils is a program of its own, and it moves when its owner takes a sprint-weaver release that was compared on both engines.

<!-- section: the-way-back -->
## The way back

The trial has a command that goes back to the Go engine at once. The roll keeps one: the Go engine stays installed as `air-apparent`, and one command takes a repository, or all of them, off the list of the choosing program. Since caramel-oxide's release it is `caramel-oxide-chooser back`, with a repository or `--all`. A fault that writes something wrong uses it first and looks for the cause after.

<!-- field: references -->
## References

- docs/specs/epics/ep006-every-repository-on-caramel-oxide.md
- docs/engineering/eng04-two-engines-over-a-release.md (what the comparison shows, and what it does not)
- docs/specs/epics/ep004-tpm-runs-on-caramel-oxide.md (the trial and its choosing program)
- mesh-intelligence/tpm docs/ARCHITECTURE.md decision 11 and docs/specs/initiatives/in004-loom-2-rust.md R3.4

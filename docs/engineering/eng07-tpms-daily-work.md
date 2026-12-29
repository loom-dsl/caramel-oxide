---
id: eng07-tpms-daily-work
title: "The Trial: tpm's Daily Work on caramel-oxide"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: introduction -->
## Introduction

From 2026-12-04, 00:27 UTC, the words of mesh-intelligence/tpm ran on caramel-oxide in place of `agent-kernel`, the Go engine. No work was made up for it. The sessions that work in tpm started the words as before, and most of them did not know of the trial. This is the record that st031-tpms-daily-work R1.5 and ep004-tpm-runs-on-caramel-oxide AC3 ask for.

The trial was to last until ten issues and one corpus release of tpm had gone through, with every start on caramel-oxide and none repeated on the Go engine (st031 R1.1). That was reached on 2026-12-05 at 02:35 UTC, after 26 hours. By then 26 issues and the release had gone through. No start failed through a fault of the engine, so the count never began again and the trial was never turned off.

| what | version |
| --- | --- |
| caramel-oxide | 0.1.0, built from commit 28fedcd until 2026-12-04, 17:10 UTC, and from commit 0c6a226 after it |
| the Go engine | v0.20261203.0, commit e0345dbf6577 |
| sdlc-manager in tpm | v0.20261203.4 at the start, v0.20261204.0 from 02:29 UTC on 2026-12-04, v0.20261204.1 from 11:17, v0.20261204.2 from 21:46 |
| machine | macOS 27.2.1, arm64, the only one that the program's words run on |

The build changed because 16 more members moved on that day (eng06-the-roll), and no fault was the reason. The change brought the words with a model and a list of the repositories that run on caramel-oxide (#282).

<!-- section: how-it-was-watched -->
## How it was watched

The program that chooses the engine writes a line for each start: the time, the engine and its build, who chose it, the word, the directory, the exit status, and the milliseconds. It writes no request and no output. The log was read four times. The reason of each start over tpm that did not exit with 0 was looked for in the transcripts of the sessions, and for some words that only read with the same request on the Go engine. The findings are comments on #244.

So the trial shows which words ran, how they ended, and that what they were to write is there. It does not hold each report against the one that the Go engine would have made. eng04-two-engines-over-a-release does that, for every word.

<!-- section: the-issues-and-the-release -->
## The issues and the release

28 issues of tpm were filed in the period, and all are closed.

| how it went | issues of tpm |
| --- | --- |
| `issue-file`, pop, and `merge`, to closed | 23: #314, #316, #318, #320, #322, #324, #326, #328, #329, #332, #336, #338, #340, #342, #344, #346, #348, #350, #352, #358, #360, #362, #364 |
| filed by `roll`, then `merge`, to closed: the upgrades of sdlc-manager | 3: #312, #334, #354 |
| the corpus release | #366 |
| closed as not planned: the upgrade to sdlc-manager/v0.20261205.0, which no member takes | #356 |

st031 R1.1 names `issue-file`, so the 23 are the count. Most of them have no start of `pop` in the log, since `issue-file` takes an issue itself when it is asked to, and pop is then a part of its run.

`release` gated and tagged corpus/v0.20261205.0 on #366, in 18.6 s on build 0c6a226. The rename of sdlc-manager to sprint-weaver needed the release, so that its stories could name their epic at a tag. All 163 starts over tpm from the filing of #366 to the tag were on caramel-oxide.

Beside these, 25 passes of a thread were saved with `pass-end`, and each is a commit of one record on origin's main of tpm. eng04 could not show that push against the real GitHub.

<!-- section: the-starts -->
## The starts

caramel-oxide made 7,429 starts over tpm and its worktrees, 4,691 on the first build and 2,738 on the second. 13 did not exit with 0. A word starts other words, and 6,768 of the starts were made that way.

| word | starts | made by a word | not exit 0 | median | longest |
| --- | --- | --- | --- | --- | --- |
| corpus-view | 7,062 | 6,686 | 0 | 0.15 s | 12.0 s |
| plate | 132 | 26 | 5 | 21.4 s | 70.1 s |
| corpus-critic | 36 | 36 | 0 | 0.05 s | 0.1 s |
| thread-record | 31 | 17 | 0 | 42.2 s | 127.2 s |
| merge | 27 | 0 | 1 | 50.7 s | 121.5 s |
| pass-end | 25 | 0 | 0 | 31.2 s | 48.6 s |
| issue-file | 24 | 0 | 1 | 11.5 s | 28.7 s |
| backlog-check | 16 | 0 | 1 | 3.0 s | 3.7 s |
| check | 14 | 3 | 1 | 9.8 s | 20.2 s |
| thread-brief | 12 | 0 | 2 | 1.5 s | 2.3 s |
| pop | 11 | 0 | 0 | 8.0 s | 9.2 s |
| issue-link | 9 | 0 | 0 | 5.5 s | 9.1 s |
| roll | 6 | 0 | 0 | 246.3 s | 275.5 s |
| upgrade | 5 | 0 | 0 | 17.6 s | 21.6 s |
| release | 3 | 0 | 2 | 18.1 s | 18.6 s |
| comment, issue-lint, thread-mark | 2 each | 0 | 0 | 0.7 s, 4.1 s, 47.7 s | 50.5 s |
| close-unplanned, corpus-write, idea-list | 1 each | 0 | 0 | 3.4 s, 0.2 s, 0.2 s | 3.4 s |
| no profile named | 7 | 0 | 0 | 0.01 s | 0.0 s |

The Go engine made 390 starts over tpm, all before 17:10 UTC on 2026-12-04. Words of members that had not moved made 388 of them, since tpm is their control repository, and a child runs on its parent's engine. A person made two. One named no profile. The other was `plate`, which only reads, to see that both engines give the same report, and they did. No start of an issue or of the release was repeated.

<!-- section: the-times -->
## The times beside the Go engine's

Most of a word's time is that of GitHub and of the commands it starts, so the two engines take about the same. The one pair in the log with the same request is that of `plate` over tpm on 2026-12-04 at 02:52 UTC: 31.6 s on caramel-oxide and 30.4 s on the Go engine.

The other starts had different requests. These are the medians until 17:10 UTC, when the other members still ran on the Go engine. Only starts that exited with 0 are in them.

| word | caramel-oxide, over tpm | the Go engine, over the other members |
| --- | --- | --- |
| corpus-view | 0.21 s of 4,433 | 0.29 s of 2,730 |
| thread-record | 38.7 s of 14 | 43.0 s of 18 |
| pass-end | 33.3 s of 19 | 29.2 s of 21 |
| issue-file | 11.2 s of 15 | 5.4 s of 86 |
| pop | 8.4 s of 9 | 8.3 s of 68 |
| check | 9.5 s of 9 | 10.1 s of 97 |
| issue-link | 5.5 s of 8 | 5.1 s of 66 |

`issue-file` takes longer over tpm because most of its starts there took the issue as well. eng04 and eng06 have the fair comparisons. The tests of eng04's comparison, 1,644 runs, took 15 min 58 s added up on the Go engine and 15 min 11 s on caramel-oxide. The 80 starts of eng06 after the move took 4 min 49 s on the Go engine and 4 min 50 s on caramel-oxide.

<!-- section: the-starts-that-did-not-succeed -->
## The starts that did not succeed

None of the 13 is a fault of the engine.

| start (UTC) | exit | why |
| --- | --- | --- |
| plate, 2026-12-04 02:43, 02:56, 03:02 | 2 | a draft of the word in a worktree of sdlc-manager: two mistakes in its scripts, and a request for a view that it did not have |
| thread-brief, 03:11, twice | 2 | the request named the document in a field that the word does not have. The Go engine refuses it with the same words |
| merge, 03:38 | 2 | started from the main checkout, and the word wants the worktree or the branch of the issue. It wrote nothing, and the next start delivered #322 |
| issue-file, 04:03 | 2 | #332 named an initiative in its Implements line, so admission refused it and the word did not take it. With the line taken out it was admitted, taken, and merged |
| plate, 14:31 | 2 | a test asked for a format that the word does not have. The Go engine refuses it with the same words |
| plate, 14:40 | 1 | the request file was not at the path that was given |
| backlog-check and check, 2026-12-05 02:06 | 2 | a new document was not yet tracked by git |
| release, 02:34, twice | 2 | `pass-end` in another session moved main of the checkout between the gate and the tag, and a release is tagged only at the commit that was gated. The third start ran in a detached worktree and tagged |

A last look, on 2026-12-05 at 04:35 UTC, found four more starts over tpm after the trial that did not exit with 0: `comment` asked with a field that it does not take, `backlog-check` over a component that a merge still to come declares, `pass-end` with a decision that was not waiting, and `issue-file` of tpm#373 with no kind, which admission refused. Each is the word's refusal of its request. None of the thirteen elsewhere since the trial was a fault of the engine either.

<!-- section: the-words-with-a-model -->
## The words with a model

None of the nine was started in tpm. The assistant does the model's part of `specify`, `implement`, and the others there, and starts the words that they call (st031, Non-goals). So the trial says nothing of these nine. eng04 compared them offline, and one of them, `draft`, ran there against a live model. AC4 of ep005-words-with-a-model asks for a start in tpm.

<!-- section: what-the-roll-has-to-know -->
## What the roll has to know

The owner had chosen that the roll waits for the words with a model (ep004 R4.2). Both came on 2026-12-04, before the trial ended. eng04 has the nine words compared on that day, and the owner said then that all members can move at once, of which eng06 is the record. What the trial showed is for the moves and releases that come after it:

- **A release of sprint-weaver and a build of the engine go together.** sdlc-manager/v0.20261205.0 holds native tool calls in its agent-core. Build 0c6a226 does not run them, and no released Go engine does. It was seen before a member merged it. sdlc-manager/v0.20261205.1 took its place, and since the roll of 2026-12-05 every member but kernel-of-truth runs it on build 0c6a226, tpm since 03:45 UTC (mesh-intelligence/tpm#371). sprint-weaver refuses to publish such a release now (mesh-intelligence/sdlc-manager#524), and for caramel-oxide the comparison before a release has to run on the build that the members use.
- **A member that has not moved reads tpm on its own engine.** Until the last one has moved, tpm's documents and records have to be read by both. kernel-of-truth is left.
- **A merge gives a check the signals of its own shell.** v0.20261204.2 started a check in the background, where a shell has SIGINT and SIGQUIT ignored, and three tests of this repository failed only in a merge (mesh-intelligence/sdlc-manager#520, mended in v0.20261205.1). A check that passes by hand and fails in a merge need not point to the engine.
- **A release of tpm's corpus wants a worktree of its own** while other sessions save passes, since each pass moves main.

<!-- field: references -->
## References

- docs/specs/stories/st031-tpms-daily-work.md
- docs/specs/epics/ep004-tpm-runs-on-caramel-oxide.md
- docs/specs/epics/ep005-words-with-a-model.md
- docs/engineering/eng04-two-engines-over-a-release.md
- docs/engineering/eng06-the-roll.md
- README.md (the canary's commands, and the log)

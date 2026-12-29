---
id: eng04-two-engines-over-a-release
title: "The Words of a Release on Two Engines: agent-kernel and caramel-oxide"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: introduction -->
## Introduction

caramel-oxide is to run the words of sprint-weaver (sdlc-manager until it was renamed on 2026-12-05) in place of `agent-kernel` (ep003-runs-sdlc-manager-words, ep005-words-with-a-model). This document is the record of what decides whether it can. It has three parts. The first is the comparison of every word, offline, which st027-every-model-free-word and st036-every-word-the-same ask for. The second is the words that write, against the real GitHub, which st029-writes-to-the-real-github asks for. The third is one word that asked a live model.

On 2026-12-05, in UTC, 95 of the 96 words of sdlc-manager/v0.20261205.2 did the same on both engines: the same transitions, the same report, and the same exit. The nine words with a model are among them, and each of their requests to the model was the same text. One word, `upgrade`, was different in one test, TestUpgradeHandsOverToSprintWeaver, by the time alone ([How the differences were settled](#how-the-differences-were-settled)). None was not run or not compared. v0.20261205.1 and v0.20261204.2 gave the same result for each of the same 96 words, and v0.20261204.1 for each of its 93. The older ones gave it for their words without a model: v0.20261204.0 for 83, v0.20261203.4 for 83, and v0.20261203.3 for 80.

Against the real GitHub, 15 of the 22 targets of sdlc-manager's suite that need it passed on both engines. The other seven failed on both, each for a reason in the suite. The words that those seven would have shown were then started by hand, and they did the same on both engines too.

The word `draft` ran once on caramel-oxide against a live model and ended in its final state.

The release sprint-weaver/v0.20261205.0, which the repository now runs, was compared too. sdlc-manager was renamed sprint-weaver on 2026-12-05, and the release changes only the names: the vendored tree is .sprint-weaver, the home is `~/.local/share/sprint-weaver`, and the variables are SPRINT_WEAVER_*. All 96 words did the same on both engines, with no difference. The engines were agent-kernel v0.20261203.0 and caramel-oxide at commit 0c6a226, and xtask at commit 482ae3d ran the comparison. The comparison over sdlc-manager/v0.20261205.2 above stays as it was run.

| what | version |
| --- | --- |
| sdlc-manager | sdlc-manager/v0.20261205.2, as installed in `~/.local/share/sdlc-manager` and vendored in .sdlc-manager, compared at commit 521ee7c, which the tag names |
| agent-kernel | v0.20261203.0, commit e0345dbf6577 |
| caramel-oxide | 0.1.0, built from commit 0c6a226 of this repository, the build that the members run |
| comparison | run by xtask of caramel-oxide at commit 141fe62 |
| machine | macOS 27.2.1, arm64 |

These are the versions of the comparison. The targets and the live run are older by a release or more, and their sections name theirs.

<!-- section: how-it-was-run -->
## How it was run

```bash
cargo build
cargo xtask compare --jobs 3
```

This is the command over the installed release. The comparison recorded here ran before the release was tagged, over commit 521ee7c of sdlc-manager, and `--home` named the archive that `mage tag:publishDryRun` built at that commit. The tag sdlc-manager/v0.20261205.2 was pushed on 2026-12-05, in UTC, at that commit. The release's archive holds the files that were compared byte for byte, all but the file named release.

No word was named, `--engine` named the canary's build of caramel-oxide, `~/.local/share/caramel-oxide-canary/caramel-oxide` at 0c6a226, and the exit status was 1, for the one word that was different. xtask was built from a clone of this repository into a directory of its own, so that no later build changed it. The command runs the tests of sdlc-manager's own suite, at the tag of the release, first on one engine and then on the other. It records each run of a word, child runs too, and holds the two records against each other (README, Build and test; xtask/src/compare). All that a word started in the second run was on caramel-oxide. Only the comparison's own recorder stood before an engine, the same one before both. The engine was started without a switch for a word with a model, because it has none any more.

The model of these runs is a script of the suite, which answers whatever it is asked. So the comparison also keeps what each turn sends to it, the messages, the manifest, and the options, and compares it as text.

The comparison held 1,766 runs against each other, 84 of them of the words with a model, and 1,158 requests to the model. The suite's tests took 17 min 5 s added up on agent-kernel and 16 min 14 s on caramel-oxide, three at a time. Nothing is decided by the time (st027, Non-goals).

The same command with `--engine "$(command -v agent-kernel)"` compares agent-kernel with itself, which checks the list of what is taken out. It ran over v0.20261204.1 and found the 93 words of that release the same and none different, over 1,162 runs and 503 requests. It was not repeated over the releases after it, for which the same things were taken out.

One test of the suite failed on both engines, and only inside the comparison: `TestMergeCodeChecksHaveTimeOfTheirOwn`. The comparison's fence is `sandbox-exec` of macOS, which does not let a setuid program such as `/bin/ps` start, and the word `merge` needs `ps` to find what an ended check started. Outside the comparison the test passes. It runs one step of `merge` and starts no word, so no run in the table is from it.

<!-- section: the-words -->
## The words

Each of the 96 words has among these runs one that succeeded and one that did not, and both engines have the same number of each (st028 R1.2 and AC2). A run that did not succeed ends with the exit status 2. Each word without a model has one whose last state is `Refused`, but for five words, which have another state for it: `Drifted` and `VendoredDrifted` in check, `Failed` in corpus-critic, `NotRefreshed` in refresh-skills, `NotTagged` in release-tag, and `NotVendored` in upgrade. Some have further states for what did not succeed, such as `Findings` in backlog-check and `NotSaved` in thread-update.

Each word with a model has five runs that did not succeed. In one the model gives five replies that are no call, and the run ends in `BudgetExceeded`. In three it reads the same file until the 100 iterations are used up, after no edit, one, or two, and they end there too. The edits move the last iteration, so that it comes in each state of the loop, `Parse` among them. `design` had no transition for that in v0.20261204.1 and ended in `Parse`. This release has it, and the run ends in `BudgetExceeded` as the others do (mesh-intelligence/sdlc-manager#488). In the fifth run nobody listens at the provider's address, and it ends in `Failed`. `implement` also has a run that it refuses. In another run of each of the nine the model gives replies that fail one after another, among them a tool that is not there, an argument that is left out or of the wrong type, and a file that is not there, and then goes on to `Done`. In one more it calls words that refuse, is told why each time, and goes on to `Done` too.

| word | result | runs compared | requests to a model | first difference, or why not run |
| --- | --- | --- | --- | --- |
| admit | the same | 5 | 0 |  |
| aggregate | the same | 5 | 0 |  |
| approve | the same | 3 | 0 |  |
| architecture-status | the same | 3 | 0 |  |
| assign | the same | 2 | 0 |  |
| backlog-author | the same | 2 | 0 |  |
| backlog-check | the same | 20 | 0 |  |
| backlog-components | the same | 6 | 0 |  |
| backlog-guide | the same | 10 | 0 |  |
| backlog-list | the same | 11 | 0 |  |
| backlog-record | the same | 25 | 0 |  |
| backlog-reviewer | the same | 3 | 0 |  |
| backlog-template | the same | 3 | 0 |  |
| check | the same | 3 | 0 |  |
| checkouts | the same | 10 | 0 |  |
| clean-up | the same | 18 | 0 |  |
| close | the same | 26 | 0 |  |
| close-completed | the same | 4 | 0 |  |
| close-delivered | the same | 13 | 0 |  |
| close-released | the same | 12 | 0 |  |
| close-unplanned | the same | 4 | 0 |  |
| comment | the same | 2 | 0 |  |
| corpus-audit | the same | 18 | 0 |  |
| corpus-critic | the same | 17 | 0 |  |
| corpus-read | the same | 462 | 0 |  |
| corpus-view | the same | 431 | 0 |  |
| corpus-write | the same | 8 | 0 |  |
| design | the same | 9 | 128 |  |
| doctor | the same | 6 | 0 |  |
| draft | the same | 8 | 123 |  |
| draft-check | the same | 5 | 0 |  |
| epic-issues | the same | 4 | 0 |  |
| goals-plan | the same | 9 | 0 |  |
| goals-push | the same | 14 | 0 |  |
| idea-add | the same | 2 | 0 |  |
| idea-end | the same | 2 | 0 |  |
| idea-list | the same | 2 | 0 |  |
| implement | the same | 9 | 124 |  |
| init | the same | 5 | 0 |  |
| install | the same | 6 | 0 |  |
| issue-documents | the same | 11 | 0 |  |
| issue-file | the same | 50 | 0 |  |
| issue-link | the same | 11 | 0 |  |
| issue-lint | the same | 23 | 0 |  |
| issue-list | the same | 4 | 0 |  |
| labels | the same | 3 | 0 |  |
| merge | the same | 20 | 0 |  |
| milestone | the same | 6 | 0 |  |
| onboard | the same | 3 | 0 |  |
| pass-end | the same | 23 | 0 |  |
| peer-read | the same | 6 | 0 |  |
| people-allocate | the same | 10 | 0 |  |
| people-list | the same | 8 | 0 |  |
| people-release | the same | 4 | 0 |  |
| people-review | the same | 3 | 0 |  |
| people-unreview | the same | 3 | 0 |  |
| plan | the same | 10 | 134 |  |
| plan-backlog | the same | 9 | 0 |  |
| plan-candidates | the same | 7 | 0 |  |
| plan-push | the same | 6 | 0 |  |
| plan-write | the same | 9 | 0 |  |
| plate | the same | 79 | 0 |  |
| pop | the same | 31 | 0 |  |
| reconcile | the same | 4 | 0 |  |
| recur | the same | 6 | 0 |  |
| refresh-skills | the same | 3 | 0 |  |
| release | the same | 3 | 0 |  |
| release-gate | the same | 6 | 0 |  |
| release-milestone | the same | 11 | 0 |  |
| release-rename | the same | 4 | 0 |  |
| release-tag | the same | 5 | 0 |  |
| reports-collect | the same | 4 | 0 |  |
| reports-init | the same | 6 | 0 |  |
| reports-path | the same | 5 | 0 |  |
| reports-previous | the same | 6 | 0 |  |
| reports-validate | the same | 4 | 0 |  |
| requirement-met | the same | 9 | 0 |  |
| reviewer | the same | 2 | 0 |  |
| roll | the same | 3 | 0 |  |
| setup | the same | 2 | 0 |  |
| site | the same | 10 | 0 |  |
| specify | the same | 10 | 133 |  |
| sprint-end | the same | 10 | 128 |  |
| sprint-end-facts | the same | 11 | 0 |  |
| sprint-end-stories | the same | 9 | 0 |  |
| status | the same | 3 | 0 |  |
| status-issues | the same | 6 | 0 |  |
| status-report | the same | 8 | 124 |  |
| status-rollup | the same | 8 | 124 |  |
| tasks | the same | 12 | 140 |  |
| thread-brief | the same | 5 | 0 |  |
| thread-mark | the same | 9 | 0 |  |
| thread-record | the same | 9 | 0 |  |
| thread-update | the same | 19 | 0 |  |
| unassign | the same | 2 | 0 |  |
| upgrade | different | 6 | 0 | TestUpgradeHandsOverToSprintWeaver, line 1 of the report: `...-weaver/agents/upgrade/profile.yaml, did not finish: 2026/12/05 01:09:58 run failed at made_up_vendor: Idle -> Vendor on CommandError: made to fail final machin...` on agent-kernel v0.20261203.0, `...-weaver/agents/upgrade/profile.yaml, did not finish: <now> run failed at made_up_vendor: Idle -> Vendor on CommandError: made to fail final machine state: Faile...` on caramel-oxide 0.1.0 (1 of its runs differ) |

<!-- section: how-differences-were-settled -->
## How the differences were settled

st027 R1.2 allows three ways.

**caramel-oxide was mended.** The stories st022 to st026 settled what their own comparisons found, and the requirement that states the behaviour names the run that showed it (srd023-the-run, srd024-the-tool-kinds). The last difference that the comparison found was in `backlog-reviewer`. It repeats in its report what a run that it starts wrote to standard error, and there caramel-oxide left the number of tokens out of the line `run complete` (srd023 R2.3).

One more showed against the real GitHub alone, in the report of `comment`. A step that calls a REST operation names in its output the server that it spoke to, and agent-kernel writes the port there also when the URL does not: `https://api.github.com:443`. The suite's stand-in always has a port in its URL, so the comparison could not show it. caramel-oxide was mended, and srd024-the-tool-kinds R5.9 states it (mesh-intelligence/caramel-oxide#240).

For the words with a model the stories st032 to st034 did the same with the conversation and the file tools (srd023 R9, srd024 R7 to R10). The comparison found no difference in any of the nine, over each of these. It ran twice over the commit of v0.20261204.1, once before that release and once after, once over the commit of v0.20261204.2, once over the files of v0.20261205.1, and once over commit 521ee7c of v0.20261205.2.

**The one difference of v0.20261205.2 is the time alone.** The test TestUpgradeHandsOverToSprintWeaver makes a child run of the upgrade fail, and the upgrade repeats the line that the child wrote to standard error. The line is `run failed at made_up_vendor: ...`, and it begins with the time. agent-kernel writes it as the local time, `2026/12/05 01:09:58`, and caramel-oxide as UTC, `2026-12-05T06:10:00Z`. With both times taken out, all five runs of that test are the same on both engines, but for the `config valid` line that the comparison already leaves out. The comparison takes out the time of `run complete` and not that of `run failed`. mesh-intelligence/caramel-oxide#299 asks it to take that time out too. No engine was mended, and no statement decides it: the form of that time is each engine's own.

**A statement decides against agent-kernel.** srd023 R8.2 lists six behaviours. No model-free word depends on one of them, so none shows in the table. For one of them, a selector with a signal, agent-kernel is asked to change (mesh-intelligence/air-apparent#1053), and so it is for the programs that a child leaves running when it is ended (mesh-intelligence/air-apparent#1052, srd024 R4.6). One more departure is the owner's decision and no statement's. Both engines are to refuse a REST path value of `.` or `..`. caramel-oxide does. agent-kernel v0.20261203.0 does not yet, and the change is merged for a later release (mesh-intelligence/air-apparent#1047, srd024 R5.2).

Three more are in the tools that work on files, and the owner decided them on 2026-12-04. The query of `find` is always a search text. A `write` through a link that leads out of the workspace is refused, also where the link's target is not there yet. And the tools take the files of a workspace that was given as `--directory .` or not at all, where agent-kernel refuses them (srd024 R10.2, R10.7). agent-kernel is asked for the same (mesh-intelligence/air-apparent#1064, mesh-intelligence/air-apparent#1065). No run of the table meets one of the three.

**No reader can see it.** These values differ between two runs of one engine, so the comparison puts a sign in their place on both sides:

- `<jv>`: corpus-view cuts what the program jv says of a document to 400 bytes, the document's path among them, so how much is left of it depends on how long the path is
- `<test>`: each test has a directory of its own on each engine, for its files; the word roll also makes a branch's name of its path
- `<mktemp>`: mktemp, which the words' scripts call, makes up a name; on macOS it does so outside the test's directory
- `#`: Go's tests and agent-kernel put a random number into the name of a temporary file, and a test numbers its directories in an order that can be a map's
- `<now>`: a time at which the test ran, as in the Date header of the suite's stand-in for GitHub
- `<commit>`: a commit that a test or a word makes holds the time, so its id changes
- `<short commit>`: the same id as git abbreviates it, to seven digits or more
- `<port>`: the suite's stand-ins listen on any free port of this machine
- `<now>`: backlog-reviewer repeats what a run that it starts wrote to standard error, and the line `run complete` there begins with the time, which agent-kernel writes as the local one
- `<duration>`: the same line ends with how long that run took

Where Loom 2.0 states nothing, agent-kernel's behaviour was taken over, and mesh-intelligence/loom-specification#83 lists each place.

<!-- section: two-words-against-github -->
## Two words against the real GitHub

The suite has a stand-in for GitHub. So `check` and `issue-list` also ran in the main checkout of this repository, against the real one and reading only (st027 R1.4). For each engine a program named `agent-kernel` came first on the PATH, started that engine, and logged the start, because the words' scripts start others by this name. Each run was on one engine alone, down to the last child.

| word | request | runs started, on each engine | report |
| --- | --- | --- | --- |
| check | this repository, with the program's control files | 73: check, corpus-critic, 68 of corpus-read, 3 of corpus-view | the same 1,574 bytes |
| issue-list | the issues of ep003-runs-sdlc-manager-words | 3: issue-list, 2 of corpus-view | the same 566 bytes |
| issue-list | the issues of st027-every-model-free-word | 2: issue-list, corpus-view | the same 338 bytes |
| issue-list | the caller's issues | 2: issue-list, corpus-view | the same 719 bytes |

<!-- section: the-targets-against-github -->
## The targets against the real GitHub

22 targets of sdlc-manager's suite need the real GitHub. They file, take, merge, and release in mesh-intelligence/sdlc-manager-rig, a repository that exists to be written to. On 2026-12-03 they ran there, first on agent-kernel and then on caramel-oxide, and never two at a time (st029 R1.1, R1.4). `githubUnit`, which tests the REST definition alone, ran with them. A target's own assertions decide whether it passes.

| target | on agent-kernel | on caramel-oxide |
| --- | --- | --- |
| backlogRig | passed, 31 s | passed, 30 s |
| cleanUp | passed, 41 s | passed, 46 s |
| closeReleased | passed, 48 s | passed, 45 s |
| issueGroup | failed, 5 min 21 s | failed, 5 min 34 s |
| labels | failed, 2 s | failed, 3 s |
| lint | failed, 2 s | failed, 2 s |
| mergeBranch | passed, 46 s | passed, 50 s |
| mergeGates | passed, 95 s | passed, 104 s |
| mergeProfile | passed, 15 min 32 s | passed, 15 min 23 s |
| onboardProfile | passed, 39 s | passed, 39 s |
| planPush | passed, 99 s | passed, 103 s |
| pop | passed, 76 s | passed, 81 s |
| programWords | passed, 3 min 44 s | passed, 3 min 49 s |
| push | failed, 2 s | failed, 2 s |
| releaseMilestone | failed, 2 s | failed, 2 s |
| releaseRig | passed, 72 s | passed, 78 s |
| reports | passed, 10 min 44 s | passed, 10 min 50 s |
| specifyFixesARefusal | failed, 3 s | failed, 2 s |
| specifyProfile | failed, 2 s | failed, 2 s |
| sprintEndRig | passed, 3 min 38 s | passed, 3 min 16 s |
| tasks | passed, 25 s | passed, 24 s |
| weeklyStatus | passed, 15 min 20 s | passed, 15 min 02 s |
| githubUnit | passed, 26 s | passed, 26 s |

| what | version |
| --- | --- |
| sdlc-manager | sdlc-manager/v0.20261203.3, commit 2a44d88, the installed release of that time |
| agent-kernel | v0.20261203.0, commit e0345dbf6577 |
| caramel-oxide | 0.1.0, built from commit 6ae4deb for `mergeProfile`, `weeklyStatus`, and the six targets that failed within seconds, and from be1af58 for the others |

As in the comparison, a program named `agent-kernel` came first on the PATH and started the engine whose turn it was. It logged each start: 372 in the turn of agent-kernel and 446 in the turn of caramel-oxide, the runs by hand below among them. Each start of a model-free word was on the engine whose turn it was, down to the last child. Two targets start a word with a model, `mergeProfile` the word `implement` and `weeklyStatus` the word `status-report`. These were on agent-kernel in both turns, with a stand-in for the model.

The engines got the credential from the environment, as in daily use. Afterwards its text was searched for in the 13,609 files that the runs and their scripts left, as it is, in base64, and in hexadecimal, also inside packed files, and in the issues, the comments, and the commits that they left in the repository. It was nowhere (st029 R1.3). The table with the issues of each target, the starts of each word, and the search are on mesh-intelligence/caramel-oxide#233.

**The seven targets that failed on both engines.** `issueGroup` fails at one assertion: it expects two labels on the issue that `recur` opens, and the word has also linted that issue since, so it has a third. Its other assertions hold. During its run on caramel-oxide another program of the owner's wrote to the repository too, and the failure was the same one. `push`, `lint`, `labels`, `specifyProfile`, `specifyFixesARefusal`, and `releaseMilestone` end before their first word, because they look for a file and a milestone of tpm that no longer have those names. mesh-intelligence/sdlc-manager#457 asks for the mend.

**The words of those targets, by hand.** So that these words write to the real GitHub too, nine of them ran in 43 steps on each engine: issue-file, issue-lint, issue-link, admit, comment, labels, milestone, release-milestone, and close-completed. The steps hold what each word refuses as well as what it writes, and a second start that must write nothing. The exit status, the last state, the report, the standard error, and what the repository held afterwards were compared. The first time, three steps of `comment` were different ([How the differences were settled](#how-the-differences-were-settled)). With caramel-oxide mended, all 43 steps are the same.

<!-- section: a-live-model -->
## One word with a live model

On 2026-12-04 at 11:12 UTC the word `draft` ran once on caramel-oxide against a live model (ep005 R3.3, st036 R1.6). It ended in `Done` with the exit status 0, after 54 iterations and 28.6 seconds.

| what | value |
| --- | --- |
| model | `deepseek-v4.1-flash:cloud`, and not the local qwen of the bindings, through the Ollama server 0.40.19 of this machine, which passes it on to Ollama's cloud |
| word | `draft` of sdlc-manager/v0.20261204.0, whose files are the same in v0.20261204.1, as are those of the words that it starts |
| caramel-oxide | 0.1.0, built from the code of commit 923dfd1, with `--allow-model`, the flag that such a word still needed then |
| repository | a scratch one under `/tmp` without a remote, with a made-up architecture, theme, initiative, and epic about a garden whose valve opens alone |
| tokens | 60,578 sent and 2,932 received |

Two things in the word's binding were changed. One is the name of the model. The other is a paragraph at the end of the system prompt, with what a person wants drafted, since the word sends its model the hierarchy and not the run's request. The word writes nothing to GitHub. The run had an environment of its own, with no credential in it and a home directory that was empty, and the dialect sends none.

The model was asked 18 times. Ten of its replies were calls that a tool took: four `read`, two `draft_check`, and one each of `list_files`, `backlog_template`, `write`, and `backlog_check`. Seven were refused as no valid call and went back to it through `report_parse_error`, at most three in a row, and a valid call came after each time. The last one called `done`. The run's record holds no text of a conversation, so it does not show what was wrong with the seven.

The model wrote one story, st001-the-valve-stays-closed-while-it-rains, under the epic that it was told. The check of it during the run says nothing about the engine or the model. `draft_check` refused to read the story back, because its script calls `agent-kernel` by name and the run's environment had no program of that name. `backlog_check` had one finding or more, and the model ended the run there. Afterwards the story was added to git and both words ran again by hand on caramel-oxide, with the programs on the `PATH`. Both ended in `Done` without a finding.

<!-- section: what-this-does-not-show -->
## What this does not show

- **How well a model does the work of a word.** The comparison asks only that both engines ask it the same and do the same with its reply. The one live run shows that the dialect works over a real connection, and nothing else.
- **A live model with any other word.** The other eight ran with a script alone.
- **Other dialects, a credential for the provider, and native tool calls.** caramel-oxide has the dialect of Ollama alone and refuses one that asks for a credential. No word of this release uses a native tool call.
- **The transitions against the real GitHub.** There the suite's assertions and the 43 steps decide, and no record of the two engines was held against the other (st029, Non-goals).
- **The words of v0.20261204.1 against the real GitHub.** The targets ran over v0.20261203.3. What has changed since in how a word writes there is one thing: `pass-end`, `thread-record`, and `thread-mark`, which are newer than the targets' release, push a commit to origin's default branch (mesh-intelligence/sdlc-manager#466). No run of them here pushed to the real GitHub. In the suite their origin is a bare repository on the machine. With v0.20261204.0, `pass-end` and `thread-record` also ran over tpm's own documents and the real tracker, with such a repository for origin: seven runs on each engine, `thread-brief` among them, five of which saved a record. The reports and the saved records were the same.
- **The words of v0.20261204.2, v0.20261205.1, and v0.20261205.2 against the real GitHub.** More has changed there since v0.20261204.1. `requirement-met` and `thread-update` are new and push such a commit too, and `merge` starts `thread-update` for the issues that it closed. `issue-file` and `issue-link` write the line that names an issue's document from the `document` of the request. This record holds no run of these releases but those of the comparisons. v0.20261205.2 reads what is stored under either name, sdlc-manager or sprint-weaver, and still writes the old one (mesh-intelligence/sdlc-manager#529), and no run here met a repository that holds the new name.
- **A word with a model against the real GitHub on caramel-oxide.** The two targets that start one had it on agent-kernel in both turns.
- **Every answer that GitHub can give.** No run met its limit on calls, an outage, or an answer that was cut off.
- **Linux.** Both engines ran on macOS.
- **The tests that did not run.** The list is that of v0.20261205.2. They were left out on both engines, and every word has a run in another test:

- mage integration:siteProfile runs the site profile on agent-kernel (1): TestSiteProfileOnAgentKernel
- needs the Go engine's source in a declarative-agents checkout beside the suite, to convert a corpus or to audit one that cites it (82): TestAdmissionLintsAsTheGoWord, TestAuditFailsOnMissingIndexedDocument, TestBacklogArchitectureReadsMarkdown, TestBacklogCheckFindsWhatTheViewRefuses, TestBacklogCheckReadsTheMarkdownTwin, TestBacklogComponentsReadsAMarkdownArchitecture, TestBacklogListReadsTheMarkdownTwin, TestBacklogMarkdownTemplatesAreTheirYAMLs, TestBacklogTemplateNamesTheEpicsOwnerInMarkdown, TestCheckRunsCorpusAudit, TestControlReadsAsLoadPolicy, TestConvertWritesRetiredInAsAString, TestConvertWritesTheFixtureCorpusAsYAMLThatPassesItsSchemas, TestCorpusGateReadsAnEncryptedBranch, TestCorpusViewReadsEachKindAsMageConvertWritesIt, TestDesignModelReadsAMarkdownArchitecture, TestDoctorChecksAndRepairsAMarkdownSystemSRD, TestDoctorExtendsForASettingNotAComment, TestDoctorReadsTheDeclaredCode, TestDoctorRefreshesACopyAReleaseLaidDown, TestDraftCheckWritesInTheFormTheCorpusHolds, TestDraftModelWritesMarkdownInAMarkdownCorpus, TestEpicIssuesReadsMarkdown, TestGoalsOverTheMarkdownCorpus, TestIdeaWords, TestIdeasOnKernel, TestInstallScriptInstallsAVerifiedRelease, TestIssueFileAndAdmissionDecideTheSameOverMarkdownSRDs, TestIssueFileDerivesAsTheGoWord, TestIssueListListsAnEpicsStoriesInMarkdown, TestMarkdownChangesNothingOnASecondRun, TestMarkdownConvertsUseCasesAndTestSuites, TestMarkdownLeavesTheRoadMapUnlinked, TestMarkdownMovesTheIssuesIntoRecords, TestMarkdownRefusesAYAMLComment, TestMarkdownRoundTripsTheFixtureCorpora, TestMarkdownWritesNothingWhenADocumentFails, TestMergeAuditsTheCorporaABranchChanges, TestMergeChecksAWatchedDocs, TestMergeDocumentReviewersReadsAConversion, TestMergeUpdatesTheRecords, TestParityInventoryIsComplete, TestPassEndKeepsThePassThatLandedFirst, TestPassEndKeepsWhatWaits, TestPassEndMovesThePhase, TestPassEndSavesToTheDefaultBranch, TestPassEndSaysWhatIsNotSaved, TestPlanBacklogOverTheMarkdownCorpus, TestPlanCandidatesOverTheMarkdownCorpus, TestPlanCorpusReadsTheMarkdownCorpus, TestPlanGapsReadsTheBaselineInEitherForm, TestPlanGapsRefusesWithNoCorpusCommand, TestPlanPushOverTheMarkdownCorpus, TestPlanWriteOverTheMarkdownCorpus, TestProgramWordsReadTheMarkdownCorpus, TestReadControlReadsMarkdownSRDs, TestReleaseCommitsComparesTheRequirementsInEitherForm, TestReleaseNextOverTheMarkdownCorpus, TestReleasePolicyReadsMarkdownSubsystems, TestRequirementMet, TestSignOffPassesOverThePlanAndIdeas, TestSiteHistoryNotesAPairItCannotCompare, TestSiteReadsAMarkdownCorpus, TestSiteSourcesRefuseADocumentThatDoesNotRead, TestSprintEndStoriesReadsAndWritesMarkdown, TestThreadBriefHoldsTheFrame, TestThreadBriefReadsWhatIsMerged, TestThreadMark, TestThreadRecordKeepsWhatItCannotRead, TestThreadRecordReadsAnotherProgramsWork, TestThreadRecordWritesTheHistory, TestThreadUpdateAsksAboutWorkAlone, TestThreadUpdateKeepsAStepSavedMeanwhile, TestThreadUpdateSavesTheRecordsAboveAnIssue, TestThreadUpdateSaysWhatIsNotKnown, TestThreadWordsReadAFilteredRepository, TestWordsReadWhatTheNextNameStores, integration:backlog, integration:backlogReads, integration:hierarchyGate, integration:objectivesAudit, integration:siteMarkdown
- needs the real GitHub, and the comparison has no credential and no network (22): integration:backlogRig, integration:cleanUp, integration:closeReleased, integration:issueGroup, integration:labels, integration:lint, integration:mergeBranch, integration:mergeGates, integration:mergeProfile, integration:onboardProfile, integration:planPush, integration:pop, integration:programWords, integration:push, integration:releaseMilestone, integration:releaseRig, integration:reports, integration:specifyFixesARefusal, integration:specifyProfile, integration:sprintEndRig, integration:tasks, integration:weeklyStatus
- pass -spec-tool to build and run the tool (1): TestSpecToolConvertsAndFormats
- this application is in no monorepo that holds agent-core (1): TestRuntimeGatesPassInTheMonorepo

<!-- field: references -->
## References

- docs/specs/epics/ep003-runs-sdlc-manager-words.md (AC4 is the gate that this record closes) and docs/specs/epics/ep005-words-with-a-model.md (its AC2 and AC3 are the gate for the words with a model)
- docs/specs/stories/st027-every-model-free-word.md, docs/specs/stories/st036-every-word-the-same.md, and docs/specs/stories/st024-two-engines-compared.md (the record and the comparison)
- docs/specs/epics/ep004-tpm-runs-on-caramel-oxide.md and docs/specs/stories/st029-writes-to-the-real-github.md (the targets against the real GitHub)
- docs/specs/stories/st028-every-word-starts-offline.md (a finished run and a refused one of each word)
- docs/specs/software-requirements/srd023-the-run.md and docs/specs/software-requirements/srd024-the-tool-kinds.md (each behaviour, with the run that showed it)
- README.md, Build and test (how to repeat the comparison)
- mesh-intelligence/loom-specification issue 83 (what Loom 2.0 does not state)
- mesh-intelligence/air-apparent issues 1047, 1052, 1053, 1064, and 1065, and mesh-intelligence/sdlc-manager issues 414 (the corpus words run a command), 446 (a refused run of each word), 457 (the seven targets), 466 (the push of `pass-end` and `thread-record`), 486 (the runs of the words with a model), 488 (the iterations that are used up in `Parse`), 529 (the name that the words read and write), and 533 (the release v0.20261205.2)
- mesh-intelligence/caramel-oxide issues 233 (the targets' table, the starts of each word, and the steps by hand) and 299 (the time of `run failed`)
- tpm's in004-loom-2-rust, R3.1 and R3.2

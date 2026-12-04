---
id: eng04-two-engines-over-a-release
title: "The Words of a Release on Two Engines: agent-kernel and caramel-oxide"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: introduction -->
## Introduction

caramel-oxide is to run sdlc-manager's words in place of `agent-kernel` (ep003-runs-sdlc-manager-words). This document is the record of what decides whether it can, for the words without a model. It has two parts. The first is the comparison of every word, offline, which st027-every-model-free-word asks for. The second is the words that write, against the real GitHub, which st029-writes-to-the-real-github asks for.

On 2026-12-04, in UTC, each of the 83 model-free words of sdlc-manager/v0.20261204.0 did the same on both engines: the same transitions, the same report, and the same exit. None was different and none was not run. The other nine words have a model and were not compared. The two releases before it gave the same result on the day before: v0.20261203.4 for the same 83 words, and v0.20261203.3 for its 80.

Against the real GitHub, 15 of the 22 targets of sdlc-manager's suite that need it passed on both engines. The other seven failed on both, each for a reason in the suite. The words that those seven would have shown were then started by hand, and they did the same on both engines too.

| what | version |
| --- | --- |
| sdlc-manager | sdlc-manager/v0.20261204.0, commit eb40266, as installed in `~/.local/share/sdlc-manager` and vendored in .sdlc-manager |
| agent-kernel | v0.20261203.0, commit e0345dbf6577 |
| caramel-oxide | 0.1.0, built from commit a7f16da of this repository |
| machine | macOS 27.2.1, arm64 |

These are the versions of the comparison. The targets ran before that release was installed, and their section names theirs.

<!-- section: how-it-was-run -->
## How it was run

```bash
cargo build
cargo xtask compare --jobs 3
```

No engine and no word was named, and the exit status was 0. The command runs the tests of sdlc-manager's own suite, at the tag of the release, first on one engine and then on the other. It records each run of a word, child runs too, and holds the two records against each other (README, Build and test; xtask/src/compare). All that a model-free word started in the second run was on caramel-oxide. Only the comparison's own recorder stood before an engine, the same one before both.

The comparison held 956 runs of model-free words against each other. The suite's 429 tests took 16 min 51 s added up on agent-kernel and 17 min 0 s on caramel-oxide, three at a time. Nothing is decided by the time (st027, Non-goals).

The same command with `--engine "$(command -v agent-kernel)"` compares agent-kernel with itself, which checks the list of what is taken out. Over the same release it found the 83 words the same and none different, also over 956 runs.

<!-- section: the-words -->
## The words

Each of the 83 words has among these runs one that succeeded and one that it refused, and both engines have the same number of each (st028 R1.2 and AC2). A refused run ends with the exit status 2. Its last state is `Refused` in all but six words: `Findings` in backlog-check, `Drifted` and `VendoredDrifted` in check, `Failed` in corpus-critic, `NotRefreshed` in refresh-skills, `NotTagged` in release-tag, and `NotVendored` in upgrade.

| word | result | runs compared | first difference, or why not run or not compared |
| --- | --- | --- | --- |
| admit | the same | 5 |  |
| aggregate | the same | 4 |  |
| approve | the same | 3 |  |
| architecture-status | the same | 3 |  |
| assign | the same | 2 |  |
| backlog-author | the same | 2 |  |
| backlog-check | the same | 19 |  |
| backlog-components | the same | 2 |  |
| backlog-guide | the same | 2 |  |
| backlog-list | the same | 2 |  |
| backlog-record | the same | 23 |  |
| backlog-reviewer | the same | 3 |  |
| backlog-template | the same | 2 |  |
| check | the same | 3 |  |
| checkouts | the same | 10 |  |
| clean-up | the same | 16 |  |
| close | the same | 19 |  |
| close-completed | the same | 4 |  |
| close-delivered | the same | 11 |  |
| close-released | the same | 12 |  |
| close-unplanned | the same | 4 |  |
| comment | the same | 2 |  |
| corpus-audit | the same | 18 |  |
| corpus-critic | the same | 17 |  |
| corpus-read | the same | 275 |  |
| corpus-view | the same | 198 |  |
| corpus-write | the same | 8 |  |
| design | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| doctor | the same | 6 |  |
| draft | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| draft-check | the same | 4 |  |
| epic-issues | the same | 4 |  |
| goals-plan | the same | 2 |  |
| goals-push | the same | 4 |  |
| idea-add | the same | 2 |  |
| idea-end | the same | 2 |  |
| idea-list | the same | 2 |  |
| implement | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| init | the same | 5 |  |
| install | the same | 6 |  |
| issue-file | the same | 10 |  |
| issue-link | the same | 3 |  |
| issue-lint | the same | 13 |  |
| issue-list | the same | 2 |  |
| labels | the same | 3 |  |
| merge | the same | 16 |  |
| milestone | the same | 6 |  |
| onboard | the same | 3 |  |
| pass-end | the same | 23 |  |
| peer-read | the same | 3 |  |
| people-allocate | the same | 10 |  |
| people-list | the same | 8 |  |
| people-release | the same | 4 |  |
| people-review | the same | 3 |  |
| people-unreview | the same | 3 |  |
| plan | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| plan-backlog | the same | 3 |  |
| plan-candidates | the same | 4 |  |
| plan-push | the same | 3 |  |
| plan-write | the same | 5 |  |
| plate | the same | 14 |  |
| pop | the same | 8 |  |
| reconcile | the same | 4 |  |
| recur | the same | 3 |  |
| refresh-skills | the same | 3 |  |
| release | the same | 3 |  |
| release-gate | the same | 6 |  |
| release-milestone | the same | 11 |  |
| release-rename | the same | 2 |  |
| release-tag | the same | 5 |  |
| reports-collect | the same | 3 |  |
| reports-init | the same | 6 |  |
| reports-path | the same | 3 |  |
| reports-previous | the same | 5 |  |
| reports-validate | the same | 2 |  |
| reviewer | the same | 2 |  |
| roll | the same | 2 |  |
| setup | the same | 2 |  |
| site | the same | 10 |  |
| specify | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| sprint-end | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| sprint-end-facts | the same | 5 |  |
| sprint-end-stories | the same | 6 |  |
| status | the same | 2 |  |
| status-issues | the same | 3 |  |
| status-report | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| status-rollup | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| tasks | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| thread-brief | the same | 5 |  |
| thread-record | the same | 6 |  |
| unassign | the same | 2 |  |
| upgrade | the same | 2 |  |

<!-- section: how-differences-were-settled -->
## How the differences were settled

st027 R1.2 allows three ways.

**caramel-oxide was mended.** The stories st022 to st026 settled what their own comparisons found, and the requirement that states the behaviour names the run that showed it (srd023-the-run, srd024-the-tool-kinds). The last difference that the comparison found was in `backlog-reviewer`. It repeats in its report what a run that it starts wrote to standard error, and there caramel-oxide left the number of tokens out of the line `run complete` (srd023 R2.3).

One more showed against the real GitHub alone, in the report of `comment`. A step that calls a REST operation names in its output the server that it spoke to, and agent-kernel writes the port there also when the URL does not: `https://api.github.com:443`. The suite's stand-in always has a port in its URL, so the comparison could not show it. caramel-oxide was mended, and srd024-the-tool-kinds R5.9 states it (mesh-intelligence/caramel-oxide#240).

**A statement decides against agent-kernel.** srd023 R8.2 lists six behaviours. No model-free word depends on one of them, so none shows in the table. For one of them, a selector with a signal, agent-kernel is asked to change (mesh-intelligence/air-apparent#1053), and so it is for the programs that a child leaves running when it is ended (mesh-intelligence/air-apparent#1052, srd024 R4.6). One more departure is the owner's decision and no statement's. Both engines are to refuse a REST path value of `.` or `..`. caramel-oxide does. agent-kernel v0.20261203.0 does not yet, and the change is merged for a later release (mesh-intelligence/air-apparent#1047, srd024 R5.2).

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

<!-- section: what-this-does-not-show -->
## What this does not show

- **The nine words with a model.** caramel-oxide has no tool that asks a model. They are the next sprint's (ep003 R6.3).
- **The transitions against the real GitHub.** There the suite's assertions and the 43 steps decide, and no record of the two engines was held against the other (st029, Non-goals).
- **The words of v0.20261204.0 against the real GitHub.** The targets ran over v0.20261203.3. What has changed since in how a word writes there is one thing: `pass-end` and `thread-record`, which are newer than the targets' release, push a commit to origin's default branch (mesh-intelligence/sdlc-manager#466). No run of them here pushed to the real GitHub. In the suite their origin is a bare repository on the machine. They also ran over tpm's own documents and the real tracker, with such a repository for origin: seven runs on each engine, `thread-brief` among them, five of which saved a record. The reports and the saved records were the same.
- **Every answer that GitHub can give.** No run met its limit on calls, an outage, or an answer that was cut off.
- **Linux.** Both engines ran on macOS.
- **The tests that did not run.** They were left out on both engines, and every model-free word has a run in another test:

- mage integration:siteProfile runs the site profile on agent-kernel (1): TestSiteProfileOnAgentKernel
- needs the Go engine's source in a declarative-agents checkout beside the suite, to convert a corpus or to audit one that cites it (72): TestAdmissionLintsAsTheGoWord, TestAuditFailsOnMissingIndexedDocument, TestBacklogArchitectureReadsMarkdown, TestBacklogCheckFindsWhatTheViewRefuses, TestBacklogCheckReadsTheMarkdownTwin, TestBacklogComponentsReadsAMarkdownArchitecture, TestBacklogListReadsTheMarkdownTwin, TestBacklogMarkdownTemplatesAreTheirYAMLs, TestBacklogTemplateNamesTheEpicsOwnerInMarkdown, TestCheckRunsCorpusAudit, TestControlReadsAsLoadPolicy, TestConvertWritesRetiredInAsAString, TestConvertWritesTheFixtureCorpusAsYAMLThatPassesItsSchemas, TestCorpusGateReadsAnEncryptedBranch, TestCorpusViewReadsEachKindAsMageConvertWritesIt, TestDesignModelReadsAMarkdownArchitecture, TestDoctorChecksAndRepairsAMarkdownSystemSRD, TestDoctorExtendsForASettingNotAComment, TestDoctorReadsTheDeclaredCode, TestDoctorRefreshesACopyAReleaseLaidDown, TestDraftCheckWritesInTheFormTheCorpusHolds, TestDraftModelWritesMarkdownInAMarkdownCorpus, TestEpicIssuesReadsMarkdown, TestGoalsOverTheMarkdownCorpus, TestIdeaWords, TestIdeasOnKernel, TestInstallScriptInstallsAVerifiedRelease, TestIssueFileAndAdmissionDecideTheSameOverMarkdownSRDs, TestIssueFileDerivesAsTheGoWord, TestIssueListListsAnEpicsStoriesInMarkdown, TestMarkdownChangesNothingOnASecondRun, TestMarkdownConvertsUseCasesAndTestSuites, TestMarkdownLeavesTheRoadMapUnlinked, TestMarkdownMovesTheIssuesIntoRecords, TestMarkdownRefusesAYAMLComment, TestMarkdownRoundTripsTheFixtureCorpora, TestMarkdownWritesNothingWhenADocumentFails, TestMergeAuditsTheCorporaABranchChanges, TestMergeChecksAWatchedDocs, TestMergeDocumentReviewersReadsAConversion, TestParityInventoryIsComplete, TestPassEndKeepsThePassThatLandedFirst, TestPassEndKeepsWhatWaits, TestPassEndMovesThePhase, TestPassEndSavesToTheDefaultBranch, TestPassEndSaysWhatIsNotSaved, TestPlanBacklogOverTheMarkdownCorpus, TestPlanCandidatesOverTheMarkdownCorpus, TestPlanCorpusReadsTheMarkdownCorpus, TestPlanGapsReadsTheBaselineInEitherForm, TestPlanGapsRefusesWithNoCorpusCommand, TestPlanPushOverTheMarkdownCorpus, TestPlanWriteOverTheMarkdownCorpus, TestProgramWordsReadTheMarkdownCorpus, TestReadControlReadsMarkdownSRDs, TestReleaseCommitsComparesTheRequirementsInEitherForm, TestReleaseNextOverTheMarkdownCorpus, TestReleasePolicyReadsMarkdownSubsystems, TestSignOffPassesOverThePlanAndIdeas, TestSiteHistoryNotesAPairItCannotCompare, TestSiteReadsAMarkdownCorpus, TestSiteSourcesRefuseADocumentThatDoesNotRead, TestSprintEndStoriesReadsAndWritesMarkdown, TestThreadBriefHoldsTheFrame, TestThreadBriefReadsWhatIsMerged, TestThreadRecordKeepsWhatItCannotRead, TestThreadRecordWritesTheHistory, integration:backlog, integration:backlogReads, integration:hierarchyGate, integration:objectivesAudit, integration:siteMarkdown
- needs the real GitHub, and the comparison has no credential and no network (22): integration:backlogRig, integration:cleanUp, integration:closeReleased, integration:issueGroup, integration:labels, integration:lint, integration:mergeBranch, integration:mergeGates, integration:mergeProfile, integration:onboardProfile, integration:planPush, integration:pop, integration:programWords, integration:push, integration:releaseMilestone, integration:releaseRig, integration:reports, integration:specifyFixesARefusal, integration:specifyProfile, integration:sprintEndRig, integration:tasks, integration:weeklyStatus
- pass -spec-tool to build and run the tool (1): TestSpecToolConvertsAndFormats
- this application is in no monorepo that holds agent-core (1): TestRuntimeGatesPassInTheMonorepo

<!-- field: references -->
## References

- docs/specs/epics/ep003-runs-sdlc-manager-words.md (AC4 is the gate that this record closes)
- docs/specs/stories/st027-every-model-free-word.md and docs/specs/stories/st024-two-engines-compared.md (the record and the comparison)
- docs/specs/epics/ep004-tpm-runs-on-caramel-oxide.md and docs/specs/stories/st029-writes-to-the-real-github.md (the targets against the real GitHub)
- docs/specs/stories/st028-every-word-starts-offline.md (a finished run and a refused one of each word)
- docs/specs/software-requirements/srd023-the-run.md and docs/specs/software-requirements/srd024-the-tool-kinds.md (each behaviour, with the run that showed it)
- README.md, Build and test (how to repeat the comparison)
- mesh-intelligence/loom-specification issue 83 (what Loom 2.0 does not state)
- mesh-intelligence/air-apparent issues 1047, 1052, and 1053, and mesh-intelligence/sdlc-manager issues 414 (the corpus words run a command), 446 (a refused run of each word), 457 (the seven targets), and 466 (the push of `pass-end` and `thread-record`)
- mesh-intelligence/caramel-oxide issue 233 (the targets' table, the starts of each word, and the steps by hand)
- tpm's in004-loom-2-rust, R3.1 and R3.2

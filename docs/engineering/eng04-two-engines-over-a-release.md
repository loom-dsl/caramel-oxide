---
id: eng04-two-engines-over-a-release
title: "The Words of a Release on Two Engines: agent-kernel and caramel-oxide"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: introduction -->
## Introduction

caramel-oxide is to run sdlc-manager's words in place of `agent-kernel` (ep003-runs-sdlc-manager-words). This document is the record of the comparison that decides whether it can, for the words without a model. st027-every-model-free-word asks for it.

On 2026-12-03 each of the 80 model-free words of sdlc-manager/v0.20261203.3 did the same on both engines: the same transitions, the same report, and the same exit. None was different and none was not run. The other nine words have a model and were not compared.

| what | version |
| --- | --- |
| sdlc-manager | sdlc-manager/v0.20261203.3, commit 2a44d88, as installed in `~/.local/share/sdlc-manager` and vendored in .sdlc-manager |
| agent-kernel | v0.20261203.0, commit e0345dbf6577 |
| caramel-oxide | 0.1.0, built from commit 7b21b82 of this repository |
| machine | macOS 27.2.1, arm64 |

<!-- section: how-it-was-run -->
## How it was run

```bash
cargo build
cargo xtask compare --jobs 3
```

Nothing else was named, and the exit status was 0. The command runs the tests of sdlc-manager's own suite, at the tag of the release, first on one engine and then on the other. It records each run of a word, child runs too, and holds the two records against each other (README, Build and test; xtask/src/compare). All that a model-free word started in the second run was on caramel-oxide. Only the comparison's own recorder stood before an engine, the same one before both.

The comparison held 826 runs of model-free words against each other, in nine minutes. The suite's 415 tests took 13 min 13 s added up on agent-kernel and 13 min 19 s on caramel-oxide, three at a time. Nothing is decided by the time (st027, Non-goals).

The same command with `--engine "$(command -v agent-kernel)"` compares agent-kernel with itself, which checks the list of what is taken out. On the same day and over the same release it found the 80 words the same and none different, also over 826 runs.

<!-- section: the-words -->
## The words

| word | result | runs compared | first difference, or why not run or not compared |
| --- | --- | --- | --- |
| admit | the same | 5 |  |
| aggregate | the same | 3 |  |
| approve | the same | 3 |  |
| architecture-status | the same | 3 |  |
| assign | the same | 2 |  |
| backlog-author | the same | 2 |  |
| backlog-check | the same | 18 |  |
| backlog-components | the same | 1 |  |
| backlog-guide | the same | 1 |  |
| backlog-list | the same | 1 |  |
| backlog-record | the same | 22 |  |
| backlog-reviewer | the same | 3 |  |
| backlog-template | the same | 1 |  |
| check | the same | 3 |  |
| checkouts | the same | 9 |  |
| clean-up | the same | 15 |  |
| close | the same | 19 |  |
| close-completed | the same | 4 |  |
| close-delivered | the same | 11 |  |
| close-released | the same | 12 |  |
| close-unplanned | the same | 4 |  |
| comment | the same | 2 |  |
| corpus-audit | the same | 18 |  |
| corpus-critic | the same | 17 |  |
| corpus-read | the same | 243 |  |
| corpus-view | the same | 164 |  |
| corpus-write | the same | 8 |  |
| design | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| doctor | the same | 5 |  |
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
| issue-lint | the same | 12 |  |
| issue-list | the same | 2 |  |
| labels | the same | 3 |  |
| merge | the same | 16 |  |
| milestone | the same | 6 |  |
| onboard | the same | 3 |  |
| peer-read | the same | 3 |  |
| people-allocate | the same | 10 |  |
| people-list | the same | 8 |  |
| people-release | the same | 4 |  |
| people-review | the same | 3 |  |
| people-unreview | the same | 3 |  |
| plan | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| plan-backlog | the same | 3 |  |
| plan-candidates | the same | 3 |  |
| plan-push | the same | 3 |  |
| plan-write | the same | 5 |  |
| plate | the same | 10 |  |
| pop | the same | 8 |  |
| reconcile | the same | 4 |  |
| recur | the same | 3 |  |
| refresh-skills | the same | 1 |  |
| release | the same | 2 |  |
| release-gate | the same | 6 |  |
| release-milestone | the same | 11 |  |
| release-rename | the same | 2 |  |
| release-tag | the same | 4 |  |
| reports-collect | the same | 2 |  |
| reports-init | the same | 6 |  |
| reports-path | the same | 2 |  |
| reports-previous | the same | 4 |  |
| reports-validate | the same | 1 |  |
| reviewer | the same | 2 |  |
| roll | the same | 1 |  |
| setup | the same | 2 |  |
| site | the same | 9 |  |
| specify | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| sprint-end | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| sprint-end-facts | the same | 4 |  |
| sprint-end-stories | the same | 5 |  |
| status | the same | 1 |  |
| status-issues | the same | 3 |  |
| status-report | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| status-rollup | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| tasks | has a model | 0 | not compared: every run of it is on agent-kernel v0.20261203.0 |
| unassign | the same | 2 |  |
| upgrade | the same | 1 |  |

<!-- section: how-differences-were-settled -->
## How the differences were settled

st027 R1.2 allows three ways.

**caramel-oxide was mended.** The stories st022 to st026 settled what their own comparisons found, and the requirement that states the behaviour names the run that showed it (srd023-the-run, srd024-the-tool-kinds). The last difference was in `backlog-reviewer`. It repeats in its report what a run that it starts wrote to standard error, and there caramel-oxide left the number of tokens out of the line `run complete` (srd023 R2.3).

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

<!-- section: what-this-does-not-show -->
## What this does not show

- **The nine words with a model.** caramel-oxide has no tool that asks a model. They are the next sprint's (ep003 R6.3).
- **A refused run of every word.** A word is the same when each run that the suite makes of it is the same, and for 23 of the 80 words the suite of this release makes no run that is refused. mesh-intelligence/sdlc-manager#446 adds those tests for a later release, and st028-every-word-starts-offline stays open until then (its R1.2 and AC2).
- **A write to the real GitHub.** The words that write ran against the suite's stand-in alone.
- **Linux.** Both engines ran on macOS.
- **The tests that did not run.** They were left out on both engines, and every model-free word has a run in another test:

- mage integration:siteProfile runs the site profile on agent-kernel (1): TestSiteProfileOnAgentKernel
- needs the Go engine's source in a declarative-agents checkout beside the suite, to convert a corpus or to audit one that cites it (63): TestAdmissionLintsAsTheGoWord, TestAuditFailsOnMissingIndexedDocument, TestBacklogArchitectureReadsMarkdown, TestBacklogCheckFindsWhatTheViewRefuses, TestBacklogCheckReadsTheMarkdownTwin, TestBacklogComponentsReadsAMarkdownArchitecture, TestBacklogListReadsTheMarkdownTwin, TestBacklogMarkdownTemplatesAreTheirYAMLs, TestBacklogTemplateNamesTheEpicsOwnerInMarkdown, TestCheckRunsCorpusAudit, TestControlReadsAsLoadPolicy, TestConvertWritesRetiredInAsAString, TestConvertWritesTheFixtureCorpusAsYAMLThatPassesItsSchemas, TestCorpusGateReadsAnEncryptedBranch, TestCorpusViewReadsEachKindAsMageConvertWritesIt, TestDesignModelReadsAMarkdownArchitecture, TestDoctorChecksAndRepairsAMarkdownSystemSRD, TestDoctorExtendsForASettingNotAComment, TestDoctorReadsTheDeclaredCode, TestDoctorRefreshesACopyAReleaseLaidDown, TestDraftCheckWritesInTheFormTheCorpusHolds, TestDraftModelWritesMarkdownInAMarkdownCorpus, TestEpicIssuesReadsMarkdown, TestGoalsOverTheMarkdownCorpus, TestIdeaWords, TestIdeasOnKernel, TestInstallScriptInstallsAVerifiedRelease, TestIssueFileAndAdmissionDecideTheSameOverMarkdownSRDs, TestIssueFileDerivesAsTheGoWord, TestIssueListListsAnEpicsStoriesInMarkdown, TestMarkdownChangesNothingOnASecondRun, TestMarkdownConvertsUseCasesAndTestSuites, TestMarkdownLeavesTheRoadMapUnlinked, TestMarkdownMovesTheIssuesIntoRecords, TestMarkdownRefusesAYAMLComment, TestMarkdownRoundTripsTheFixtureCorpora, TestMarkdownWritesNothingWhenADocumentFails, TestMergeAuditsTheCorporaABranchChanges, TestMergeChecksAWatchedDocs, TestMergeDocumentReviewersReadsAConversion, TestParityInventoryIsComplete, TestPlanBacklogOverTheMarkdownCorpus, TestPlanCandidatesOverTheMarkdownCorpus, TestPlanCorpusReadsTheMarkdownCorpus, TestPlanGapsReadsTheBaselineInEitherForm, TestPlanGapsRefusesWithNoCorpusCommand, TestPlanPushOverTheMarkdownCorpus, TestPlanWriteOverTheMarkdownCorpus, TestProgramWordsReadTheMarkdownCorpus, TestReadControlReadsMarkdownSRDs, TestReleaseCommitsComparesTheRequirementsInEitherForm, TestReleaseNextOverTheMarkdownCorpus, TestReleasePolicyReadsMarkdownSubsystems, TestSignOffPassesOverThePlanAndIdeas, TestSiteHistoryNotesAPairItCannotCompare, TestSiteReadsAMarkdownCorpus, TestSiteSourcesRefuseADocumentThatDoesNotRead, TestSprintEndStoriesReadsAndWritesMarkdown, integration:backlog, integration:backlogReads, integration:hierarchyGate, integration:objectivesAudit, integration:siteMarkdown
- needs the real GitHub, and the comparison has no credential and no network (22): integration:backlogRig, integration:cleanUp, integration:closeReleased, integration:issueGroup, integration:labels, integration:lint, integration:mergeBranch, integration:mergeGates, integration:mergeProfile, integration:onboardProfile, integration:planPush, integration:pop, integration:programWords, integration:push, integration:releaseMilestone, integration:releaseRig, integration:reports, integration:specifyFixesARefusal, integration:specifyProfile, integration:sprintEndRig, integration:tasks, integration:weeklyStatus
- pass -spec-tool to build and run the tool (1): TestSpecToolConvertsAndFormats
- this application is in no monorepo that holds agent-core (1): TestRuntimeGatesPassInTheMonorepo

<!-- field: references -->
## References

- docs/specs/epics/ep003-runs-sdlc-manager-words.md (AC4 is the gate that this record closes)
- docs/specs/stories/st027-every-model-free-word.md and docs/specs/stories/st024-two-engines-compared.md (the record and the comparison)
- docs/specs/software-requirements/srd023-the-run.md and docs/specs/software-requirements/srd024-the-tool-kinds.md (each behaviour, with the run that showed it)
- README.md, Build and test (how to repeat the comparison)
- mesh-intelligence/loom-specification issue 83 (what Loom 2.0 does not state)
- mesh-intelligence/air-apparent issues 1047, 1052, and 1053, and mesh-intelligence/sdlc-manager issues 414 (the corpus words run a command) and 446 (a refused run of each word)
- tpm's in004-loom-2-rust, R3.1 and R3.2

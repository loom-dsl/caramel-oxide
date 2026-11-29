---
id: eng01-loc-estimation-lifecycle
title: LOC Estimation Lifecycle
---

<!-- field: introduction -->
## Introduction

We track two numbers for every code issue: an Estimated LOC recorded at
push time (before implementation begins) and an Actual LOC recorded at pop
time (after the PR merges). The pair lets the recurring audit compare
estimate against actual across passes and answer whether the model's
estimating is getting better or worse. Without both values the
estimation-accuracy axis cannot run, and without the axis the audit
loses a signal it was designed to track.

Documentation issues do not carry LOC estimates. The lifecycle applies
only to code issues — issues whose deliverable_type is code.

Already-closed issues cannot be retrofitted with estimates. We start
tracking going forward from the first code issue opened after this
guideline lands.

<!-- section: where-estimates-and-actuals-live -->
## Where estimates and actuals live

The estimate lives in the issue body, added as a structured field
when the issue is pushed (before implementation). The actual lives in
the closing comment, added when the issue is popped (after the PR
merges). Both use the same markdown line format so a reader or script
can grep them from the issue thread.

The issue body gains one line at push time:

    Estimated LOC: <N>

The closing comment gains one line at pop time:

    Actual LOC: <N>

N is a positive integer: the agent's best guess at push time, and the
real count from the PR diff at pop time. The actual counts production
code lines (non-blank, non-comment) across all files touched by the
PR, excluding test files. We use the same definition the audit uses
so the comparison is apples-to-apples.

<!-- section: when-to-record-each-value -->
## When to record each value

Record the estimate at push time — the moment the issue is popped
into a worktree and before any code is written. The estimate is a
prediction, not a commitment; it should reflect the agent's best
guess given the required reading and the files list.

Record the actual at pop time — after the PR merges and the diff is
known. Count production code lines from the merged commit, not from
the worktree at any intermediate state. The actual is a measurement,
not an estimate.

<!-- section: scope -->
## Scope

The lifecycle applies to code issues only. Documentation issues
(deliverable_type: documentation) do not carry LOC estimates because
their output is prose, not code. A code issue that also touches
documentation files records only the code lines in its actual.

<!-- section: retroactive-recording -->
## Retroactive recording

Issues closed before this guideline landed have neither an estimate
nor an actual. We do not backfill them. The audit acknowledges this in
its Previous Audits section: the estimation-accuracy axis starts from
the first code issue opened after this guideline, not from the
project's first commit.

<!-- section: audit-integration -->
## Audit integration

The recurring audit (issue title starting with "Recurring: Audit")
reads the Estimated LOC and Actual LOC lines from each closed code
issue and computes the ratio actual/estimate per issue, the mean
ratio across issues, and the trend across passes. A mean ratio near
1.0 means the estimates are accurate; a ratio below 0.5 or above 2.0
flags a sizing problem the audit reports. The audit does not invent
values for issues missing one or both fields — it skips them and
notes the skip count.

<!-- section: enforcement-at-pop-time -->
## Enforcement at pop time

The actual is enforced, not just instructed. The gh-issue-pop Phase 5
workflow refuses to open the PR, post the completion comment, or merge
when a code issue lacks an `Actual LOC:` line. The gate is structural:
it halts the workflow and reports the offending issue numbers, rather
than advisory text the next context-reset executor drops. The gate
applies to both the single-issue path (the completion comment) and the
multi-sub-issue path (each closed sub-issue's completion comment).
Documentation issues do not carry LOC and are exempt.

The recurring audit treats a closed code issue lacking `Actual LOC` as a
finding: the estimation-accuracy axis skips the issue and notes the skip
count, and the audit files the gap as a finding so the next pass sweeps
it. The gate and the audit reinforce each other — the gate prevents new
gaps, the audit catches any that slip through.

<!-- field: references -->
## References

- docs/constitutions/issue-format.yaml
- docs/constitutions/execution.yaml
- gh-issue-pop skill (Phase 5 -- Actual LOC gate)

---
id: srd022-a-workflow-as-a-tool
title: "A workflow as a tool of an agent's machine"
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- component: runner

<!-- field: problem -->
## Problem

An agent's machine may need an answer that takes several agents to give. The owner's position is that calling a workflow through the runner is then a tool like any other: the machine dispatches it, waits, and goes on with its output. This SRD states that tool for st018-the-workflow-tool-spec: how it is declared, which signals it gives the machine, what it returns, and when to use it.

It needs no new kind of tool. Loom 2.0 has the exec tool, whose exit code chooses its signal and whose output can be read as JSON (R-TOOL-006, R-TOOL-009), and the runner's command already ends that way (srd019 R1.2). The tool is therefore a declaration and a convention, and the engine runs it as it runs any program. Nothing here has been built. The trial of ows-rs ran no workflow as a tool (docs/engineering/eng03-the-ows-rs-trial.md), so what R4 lists is open.

<!-- field: goals -->
## Goals

- G1: An author of an agent can declare a tool that runs a workflow, and route each way it can end.
- G2: An author can tell from this SRD when the work belongs in a tool and when in the outer workflow.

<!-- req: R1 -->
## R1 - The declaration

<!-- req: R1.1 -->
### R1.1

A tool that runs a workflow is an exec tool whose `binary` is `caramel` and whose `args` are `workflow`, `run`, and the workflow. One `argv` entry passes the tool's input as the argument after it, which is the instance's input (srd019 R1.1). The workflow is a constant in `args` and never comes from the input, so a model that chooses the tool does not choose what runs.

<!-- req: R1.2 -->
### R1.2

`caramel workflow run --service <url> <namespace>/<name> [<input>]` runs the workflow at a service. It starts an instance there, reads its result until the instance has ended, and then writes and exits as srd019 R1.2 states. It uses the service's start and read operations and needs no other. `--service` defaults to the environment variable `CARAMEL_WORKFLOW_SERVICE`.

<!-- req: R1.3 -->
### R1.3

An agent that runs under a workflow uses the service form. The workflow's own agents answer to a runner, and a command inside an agent's pod is no address they can reach. An Agent's `env` gives the variable on a cluster, and the stand-in sets it for the agents it starts (srd021). An agent that runs alone on one host names a document's file instead and needs no service.

<!-- req: R1.4 -->
### R1.4

The tool's signature emits, for each signal, a message of the type its output has. The success message has the type of the workflow's output, which the author declares, and an error's message has the fields of the specification's error object that the machine reads, such as `status` and `detail`.

<!-- req: R1.5 -->
### R1.5

The tool is declared `irreversible`, since nothing undoes a workflow that completed. A workflow that failed has undone its own steps in its `catch`. An agent that has to undo a completed one calls another workflow for it.

<!-- req: R2 -->
## R2 - Signals and output

<!-- req: R2.1 -->
### R2.1

The tool's `outcomes` map the command's exit codes, so that a machine can tell the ends of a workflow apart. 0 is `ToolDone`, with the workflow's output. 1 is `WorkflowFailed`, with the error. 3 is `WorkflowTimedOut`, with the error, when the workflow's own `timeout` ended it. Each of the three parses the output as JSON. The default row is `ToolFailed`, with the text of the fault, when no instance ran or its result could not be read.

<!-- req: R2.2 -->
### R2.2

A machine handles each of them, and `CommandError`, as it does any tool's signals, and the checker refuses one that does not. A workflow that ended in an error is an answer the machine can act on. An author who does not need to tell the errors apart maps 1 and 3 to one signal.

<!-- req: R2.3 -->
### R2.3

The workflow's `timeout` is shorter than the machine's `command_timeout`, which bounds every dispatch (R-MACH-013). The other way round, the engine ends the command first, and the machine gets `CommandError` and does not learn how the workflow ended.

<!-- req: R2.4 -->
### R2.4

A command that is told to terminate stops at once. Without `--service`, it first ends its instance as failed and deletes the agents the instance owns (srd021 R3.3). Only a command with a `--state` file leaves its instance unfinished, for the next start to resume (srd019 R4.2). With `--service` the instance goes on at the service and nobody reads its result, as no operation cancels an instance. An agent whose run is repeated starts a new instance, so a workflow used as a tool is safe to run twice or takes a key for its work in its input.

<!-- req: R3 -->
## R3 - When to use it

<!-- req: R3.1 -->
### R3.1

The tool is for a side request, something the agent needs answered to go on with its own work. The machine has a state to return to, and the agent's reply to its own caller depends on the answer.

<!-- req: R3.2 -->
### R3.2

Work that passes from one agent to the next belongs in the outer workflow. The sign of it is a machine that enters a terminal state as soon as the tool returns, with the tool's output as its own. The agent then ends with the state that says so, and the outer workflow's `switch` picks the next agent. Only there can one `catch` undo every step, and only there is the order of the work in one place.

<!-- req: R3.3 -->
### R3.3

A workflow used as a tool sends nothing to the agent that waits for it, nor to an agent that waits for that one. An agent in service mode would wait for itself. Nothing checks this: the calls are in two documents, and Loom 2.0's rule against such a cycle covers an application's channels only (R-APP-005). The time limits end the wait.

<!-- req: R4 -->
## R4 - What is open

<!-- req: R4.1 -->
### R4.1

An `argv` entry is assumed to be able to pass one input field as one positional argument, with a value that is not a string as its JSON text (R1.1). Loom 2.0 does not state the form of an entry. mesh-intelligence/loom-specification#79 asks for it.

<!-- req: R4.2 -->
### R4.2

The output of a command is assumed to be its standard output alone when an outcome parses it as JSON, so that the runner's log on standard error does not break it (R2.1). R-TOOL-009 says the row decodes "the output" and no more. This is read in loom-specification at loom-specification/v2.0.0.

<!-- req: R4.3 -->
### R4.3

An agent's pod is assumed to reach the runner's service, and the image it runs to hold the `caramel` binary. The image of caramel-oxide would, and agent-kernel's does not (R1.3).

<!-- req: R4.4 -->
### R4.4

One service is assumed to hold an instance and, at the same time, the instance that a tool of one of its agents started. They are two instances like any others (srd019 R1.3), and the wait of one does not stop the other, which the trial showed for two instances on a cluster (`kind.sh runs concurrent`). It did not run one that an agent of the other had started.

<!-- req: R4.5 -->
### R4.5

Nothing compares the type a tool declares for its success with what the workflow returns. A result of another shape ends in the signal the engine gives an output that does not decode. Loom 3.0's checker could read both documents.

<!-- req: R4.6 -->
### R4.6

No run of the trial says anything of R1 to R3. They stay open until the engine's exec tool is built (ft003) and a workflow is tried as one.

<!-- field: non_goals -->
## Non-goals

- A new kind of tool in Loom 2.0, and a change to it in this repository.
- Starting a workflow without waiting for it.
- A workflow that starts another by the specification's `run`, which srd019 R2.3 refuses.
- Cancelling an instance whose agent has gone.
- Keeping an agent from a service it can reach. An exec tool has the whole authority of its agent (R-TOOL-009).

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

An agent's machine dispatches a workflow as a tool and takes the transition of its end: with the output when it completed, with the error when it failed or ran out of time, and with the fault when it never ran.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.4](#r14)
- [R2.1](#r21)
- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- `caramel check` over a declaration set with such a tool, and over one whose machine leaves out a signal (R1.1, R1.4, R2.2)
- a test that runs the machine against a workflow with each of the four ends (R2.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The same tool gives the same signals through a service, on a cluster and on one host.

<!-- field: traces -->
#### Traces

- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- a CLI test of `--service` against a service on one host, over each end, an unknown workflow, and a service that is not there (R1.2)
- a test with the variable set and not set (R1.2, R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

A command that is ended leaves no agent behind that its own instance owned.

<!-- field: traces -->
#### Traces

- [R2.4](#r24)

<!-- field: tests -->
#### Tests

- a test that terminates the command while its workflow waits, with and without `--service` (R2.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

An author can decide between the tool and the outer workflow, and set the limits, from this SRD.

<!-- field: traces -->
#### Traces

- [R1.5](#r15)
- [R2.3](#r23)
- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)

<!-- field: tests -->
#### Tests

- owner review, with one example of each side of the line (R1.5, R2.3, R3.1, R3.2, R3.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC5 -->
### AC5

What is open is listed.

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)
- [R4.4](#r44)
- [R4.5](#r45)
- [R4.6](#r46)

<!-- field: tests -->
#### Tests

- owner review, and a read against docs/engineering/eng03-the-ows-rs-trial.md (R4.1 to R4.6)

<!-- field: applicability -->
#### Applicability

local

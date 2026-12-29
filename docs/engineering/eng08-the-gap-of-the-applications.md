---
id: eng08-the-gap-of-the-applications
title: "The Gap of the Applications: What caramel-oxide Lacks to Run Their Agents, and What It Builds"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: introduction -->
## Introduction

writing-manager, loom-examples, and cohere-demo-private have 28 agents that air-apparent, the Go engine for Loom 2.0, loads. On 2026-12-04 caramel-oxide loaded two of them, loom-examples' issue-orchestrator and work-issue. A side session measured what it lacks for the others. This document keeps that measure as 45 rows, L1 to S10, which ep008-the-applications-run and its stories cite by their ids.

air-apparent grew by additions, and a copy of it would bring its accidents into caramel-oxide. So on 2026-12-05 the owner asked for a verdict on each row before anything is built (caramel-oxide#323). A row gets one of three verdicts:

- **build**: caramel-oxide does it as air-apparent's documents state it, or, where no document does, as a run of air-apparent shows it, written into the SRDs first (st045-the-applications-spec).
- **clean form**: the application changes to a form that air-apparent loads too, by an issue in its own repository, and caramel-oxide reads only that form. Both engines are then still compared over the same files.
- **not built**: Loom 3.0 drops it, or only an agent that stays on air-apparent needs it.

Table 1: The verdicts.

| verdict | rows | points of the list |
| --- | --- | ---: |
| build, part one | L1, L3, L4, L5, C1, C2, C3, C4, P1, P2, M1, M2, M3, M4 (granite), M5, D1, D2, D3, D4 | 15 |
| build, part two | C8, M4 (cohere), M6, D5 to D11, S7 | 6 |
| clean form | L2, L6, L7 | 1, and none in caramel-oxide |
| not built | L8, C5, C6, C7, S1, S2, S3, S4, S5, S6, S8, S9, S10 | 12.5 |

The rows that are not built are, all but one, what the seven agents that serve web requests use to serve: the server that an agent declares and launches, its routes, its views, and the observers' client. Loom 3.0 drops all of it (see "What Loom 3.0 keeps of serving"). So the seven stay on air-apparent until their applications move to 3.0. What their machines do for each request is built, so that the move changes only their front.

<!-- section: method -->
## Method

- air-apparent v0.20261203.0 (e0345dbf6577). caramel-oxide main 7dcc3e6. loom-examples bd7715d, writing-manager 97604b09, cohere-demo-private d0ce4310, loom-specification d8972f8.
- Each agent was resolved with `air-apparent --dump-config`, and only names and structure were read: tool types, init, configuration fields, machine fields, REST clients and servers, and profile fields.
- A copy of caramel-oxide was patched to report each gap and pass over it instead of stopping at the first refusal. With every gap passed over, all 28 pass. The request machines that the `machine_request` servers run were checked the same way, through profiles made for the measure.
- One offline run of air-apparent checked the grammar of expansion (L1).
- On 2026-12-05 the clean forms were loaded on air-apparent v0.20261203.0 with `--validate-config`, each in a copy of its application: writing-manager's voice-critic, workflow-orchestrator, and specialist-editor with `kind: machine` (L2); loom-examples' chatbot and rag-server with `tools: []` (L6); and loom-examples' chatbot with the type's unit imported by the unit that names it (L7). All loaded. A copy of loom-examples' corpus-ingest without `compensation` was refused: "operation "add_records" is compensatable without an executable compensation target" (C4).
- No Go source and no Go test of air-apparent was read.

Sizes use half points on the reference scale: caramel-oxide's whole REST client was 5, its model step 5, and its four file tools 2. WM is writing-manager, EX is loom-examples, CO is cohere-demo-private. "Request machines" are the machines that `machine_request` servers run. They are not among the 28 profiles.

<!-- section: loader-and-language -->
## The loader and the language

Table 2: The rows of the loader and the language.

| id | thing | needed by | where it is written | points | verdict | why |
| --- | --- | --- | --- | ---: | --- | --- |
| L1 | `${NAME}` and `${NAME:-default}` expanded as text before the parse, in tool-declaration and rest-definition files and in a fragment's or a template's path | 25 of 28: all but issue-orchestrator, work-issue, and WM corpus-reader | agent-core's srd013 R5.6 and R5.7, rest-tool-format.md "Environment expansion", srd052 and srd064 R2.1 for paths. The grammar only a run shows: only names matching `[A-Za-z_][A-Za-z0-9_]*` expand, an unset name without a default gives the empty text, `${1:-x}`, `${x#y}`, and `$NAME` stay as written, and machine files are not expanded. Loom 2.0 has no statement | 2 | build | 25 agents need it, and air-apparent's documents state it and keep it to two kinds of file. st045 writes the grammar as a proposal to loom-specification, which names one edge for it to decide: an unset name without a default gives the empty text without a word |
| L2 | `kind: machine-profile` read as `kind: machine` | 6: WM specialist-editor, its style, tells, and voice editors, voice-critic, workflow-orchestrator | srd062, deprecated; srd064 R4.1 and R6.2 | 0.5 | clean form | air-apparent calls the alias deprecated and says it "loads for one more release". The six machine files of writing-manager declare `kind: machine`, which air-apparent loads |
| L3 | a machine template without `name` (agent-core's embed-query, embed-document, and rerank), checked only as far as it can be when it is included | 9: corpus-ingest (EX, CO, WM, WM catalog), WM corpus-reader, structure-rag, tells-rag, tightening-rag, voice-rag | srd064 R1.2 and R4.3; srd054 R1.1. Against R-MACH-001, R-MACH-011, and R-MACH-012 as written, which judge the template alone | 1 | build | The templates are agent-core's, which the applications include and which neither changes. The checks judge the composed machine, by a reading that the owner agrees to and that goes on the list for loom-specification |
| L4 | a final state that `exit` maps is not declared in the result | the same 9 | srd064 R2.3; R-MODEL-005 does not say | 0.5 | build | One rule of composition, with L3 |
| L5 | `<package>:<path>` for packages other than agent-core-tools, resolved through the nearest packages.yaml | 5: corpus-ingest (EX, CO), observer (EX, CO), EX chatbot | the applications' srd014 R3.1 | 1 | build | A documented rule, and part one's corpus-ingest agents need it |
| L6 | `tools:` with no value read as an empty list | 2: EX chatbot and EX rag-server | only a run shows it; R-TOOL-006 asks for a sequence | 0.5 | clean form | The two declaration files write `tools: []`, which Loom asks for and air-apparent loads. caramel-oxide keeps R-TOOL-006 as written |
| L7 | a type reached through the importing unit's closure and not the declaring unit's own imports (`builtin-types-retrieval.QueryResult` in request-fanout-declarations-types.yaml) | 2: EX chatbot, CO chatbot, in their request machines | srd051 R1.5 and R7.8 speak of the closure; caramel-oxide checks each unit by its own imports | with L6 | clean form | The unit that names the type imports it, which air-apparent loads. caramel-oxide keeps checking each unit by its own imports |
| L8 | the address rule of a server: `allow_public_listener` under `limits.network`, and an address that is a fragment parameter | 4: EX chatbot, EX rag-server, CO chatbot, CO exporter | rest-tool-format.md "Network policy"; R-REST-002 puts it on the server | 0.5 | not built | It is the rule of a server that an agent declares, which Loom 3.0 drops (R-REST-002) |

<!-- section: rest-client-and-compose -->
## The REST client and compose

Table 3: The rows of the REST client and compose.

| id | thing | needed by | where it is written | points | verdict | why |
| --- | --- | --- | --- | ---: | --- | --- |
| C1 | auth `type: none` | 18, and request machines | srd058 R1.5 | 0.5 | build | Documented, and nearly every agent that calls a service uses it |
| C2 | `body_source: previous_result` with a `$.path` input mapping, and an operation with no body source | 15 (53 of 102 uses) | srd028 R12.1 and R13.4 | 1 | build | Documented |
| C3 | the body-schema keywords `minimum` and `maximum` | 6: EX rag-server's request profile, 4 specialist editors, workflow-orchestrator | rest-tool-format.md, body_schema, which names no subset of JSON Schema | 0.5 | build | Keywords of JSON Schema, which the format names |
| C4 | an operation's `compensation` (chroma.add_records), accepted and never run | 4: corpus-ingest (EX, CO, WM, WM catalog) | srd028 R10 | 0.5 | build | It belongs to the operation's reversibility, which Loom 2.0 states, and air-apparent refuses a compensatable operation without it. caramel-oxide accepts it and runs no compensation, as ep008's non-goals say |
| C5 | `rest_client_get` | 2: EX and CO observer | srd028 R3.1 | 0.5 | not built | Only the observers use it. In Loom 3.0 an observer, which only watches, is an ordinary program and no agent (loom-specification's eng04-loom-3-0-review, question 3), so they stay on air-apparent |
| C6 | a client without `base_url`, its base URL chosen for each call | 2: EX and CO observer | srd028 R14.1, R14.6, R14.7 | 1 | not built | The observers only, as C5 |
| C7 | the limits `tls.ca_file`, `max_request_bytes: 0`, and a bearer `token_ref: file:` | 2: EX and CO observer | srd028 R15.1 and R15.2; what 0 means no document states | 0.5 | not built | The observers only, as C5 |
| C8 | an operation's `params.headers` | CO chatbot's request machine | srd028 R15.2 | 0.5 | build, part two | Documented, and the headers of a call stay in Loom 3.0 (R-REST-001, a `call: http` function) |
| P1 | compose's slot `{{ json name }}` | 7, and the request machines of EX chatbot, CO chatbot, CO rag-server | only a run shows it; srd022 R7.3 says only "flat substitution" | 0.5 | build | Seven agents need it. st045 writes it into srd024 first, and a slot that caramel-oxide cannot fill is refused |
| P2 | compose's input `$.`, the whole previous output | the same 7, and the chatbots' request machines | only a run shows it | 0.5 | build | As P1 |

<!-- section: model-step -->
## The model step

Table 4: The rows of the model step.

| id | thing | needed by | where it is written | points | verdict | why |
| --- | --- | --- | --- | ---: | --- | --- |
| M1 | invoke_llm's `llm_timeout` | 16 | llm-config-format.md | 0.5 | build | Documented |
| M2 | invoke_llm's `user_prompt_from` and `answer_only` | 7, and the chatbots' request machines | `answer_only` is named in srd058 R6.2; no document states `user_prompt_from` | 1 | build | Seven agents need them. st045 writes them into srd024 first |
| M3 | `provider: ollama` in place of `dialect:` | 6: the WM editors | srd058 R3.2; srd017 R2.7 | 0.5 | build | Documented |
| M4 | the response profiles granite and cohere | granite: the 6 WM editors; cohere: CO chatbot's request, audit, and summarize machines | srd017 R2.1, R2.4, R2.8; srd048 R4.6; agent-core's profile YAML files | 1 | build: granite in part one, cohere in part two | The profiles are data in agent-core's YAML, read and not copied into code. st045 writes what each step does |
| M5 | the budget `max_duration` | 6: the WM editors | machine-format.md; R-MACH-013 | 1 | build | Loom 2.0 states it |
| M6 | Cohere's chat dialect: a bearer credential through the resolver, a text selector with a filter, `text_required`, usage selectors | CO chatbot's request, audit, and summarize machines | srd058 R1.5, R2.1, R3.5; srd048 R5.1 and R5.3; the filter and `text_required` only the dialect file's comment and a run show | 1.5 | build, part two | A provider that the MODEL family keeps in Loom 3.0. st045 writes the filter and `text_required` first |

<!-- section: data-words -->
## The data words

Table 5: The rows of the data words.

| id | thing | needed by | where it is written | points | verdict | why |
| --- | --- | --- | --- | ---: | --- | --- |
| D1 | `normalize_vector` | 9, and EX chatbot's request machine | srd022 R7.12 | 0.5 | build | Documented |
| D2 | `list_resource` | 4: corpus-ingest | srd031 R2 to R5 | 1 with D3 | build | Documented, with path safety like the file tools |
| D3 | `read_resource` | 4: corpus-ingest | srd031 R4 and R5 | with D2 | build | As D2 |
| D4 | `parse_structured` with its subset of JSON Schema | 7, and the chatbots' request machines | srd022 R7.4 | 2 | build | Documented |
| D5 | `select_subset` | the request machines of EX chatbot, CO chatbot, CO rag-server | srd022 R7.2 | 1.5 for D5 to D10 | build, part two | Documented, and an engine's own builtins stay in Loom 3.0 (R-TOOL-006 there: a function or a builtin) |
| D6 | `partition` | the request machines of EX and CO chatbot | srd022 R7.1 and R7.8 | with D5 | build, part two | As D5 |
| D7 | `render_each` | the request machines of EX chatbot, CO chatbot, CO rag-server | srd022 R7.3 and R7.8 | with D5 | build, part two | As D5 |
| D8 | `project` | CO chatbot's request machine | srd022 R7.7 and R7.11 | with D5 | build, part two | As D5 |
| D9 | `flat_map` | CO chatbot's request, harvest, and search machines | srd022 R7.9 | with D5 | build, part two | As D5 |
| D10 | `reorder_by_index` | CO chatbot's request machine | srd022 R7.10 | with D5 | build, part two | As D5 |
| D11 | `pipeline` | CO chatbot's request and harvest machines, CO rag-server's ingest machine | srd049 R2.1 and R2.2 | 0.5 | build, part two | As D5 |

The seven words of part two are small and each documented, but together they are a little language for reshaping JSON that grew one word at a time. A design with fewer, more general words is an idea for Loom 3.0 and is not this epic's.

<!-- section: serving -->
## Serving

Table 6: The rows of serving.

| id | thing | needed by | where it is written | points | verdict | why |
| --- | --- | --- | --- | ---: | --- | --- |
| S1 | `rest_server_launch` | 7: EX chatbot, observer, rag-server; CO chatbot, exporter, observer, rag-server | srd029 R2 and R7 | 3 for S1 to S4 | not built | A server that an agent declares and launches, which Loom 3.0 drops (R-REST-002, R-APP-016) |
| S2 | `rest_server_stop` | the same 7 | srd029 R4 and R11.9 | with S1 | not built | As S1 |
| S3 | `rest_await_event` | the same 7 | srd027 R10.1 to R10.5; srd029 R11 | with S1 | not built | As S1 |
| S4 | a server's queue, shutdown, `lifecycle_exit`, and the bindings `health` and `emit_signal` | 9 | srd029 R5, R7, R11 | with S1 | not built | As S1. In Loom 3.0 the engine answers the health route by itself |
| S5 | `exit_agent` | the same 7 | srd026 R7.1 to R7.10 | 0.5 | not built | Only the seven use it. In Loom 3.0 the engine exits 0 once its reply is taken (R-RUN-008) |
| S6 | the `machine_request` binding: a route that runs a request profile's machine for each request | 5: EX chatbot, EX rag-server, CO chatbot, CO exporter, CO rag-server | srd030; R-MACH-005 | 3 | not built | A binding of a route, which Loom 3.0 drops. The machines it runs are built, and are compared through a profile made for the test |
| S7 | `for_each` with `mode: parallel` and `max_concurrency` | EX and CO observer (8 loops each), CO chatbot's request machine | srd006 R5.2; srd069; machine-format.md; R-MACH-016 and R-MACH-017 | 1.5 | build, part two | Loom states it and keeps it in 3.0 |
| S8 | the views of `read_state`, `stream_events`, and an OpenAPI document | 7 | srd033 R2 to R9; srd029 R8 | 2 | not built | Views served on an agent's routes, which Loom 3.0 drops |
| S9 | `static_assets`, `monitor_proxy`, and `redirect` | 4: EX and CO chatbot, EX and CO observer | `static_assets`: srd029 R5.9 and R5.10; the other two only a run shows | 1 | not built | Routes, which Loom 3.0 drops, and two of them no document states |
| S10 | a machine's `metric_labels` checked at load, its `view_tags` and the states' `tags` kept | metric_labels: EX chatbot and rag-server; tags: CO chatbot's request machines | srd032 R3.2; srd033 R3.1 and R8 | 0.5 | not built | caramel-oxide keeps a machine's keys that it does not know already, so the request machines load. A check of `metric_labels` serves the views of S8 |

<!-- section: what-loom-3-keeps-of-serving -->
## What Loom 3.0 keeps of serving

In Loom 3.0 an agent serves no routes of its own (R-REST-002, dropped by the owner's decision of 2026-12-04, loom-specification's eng04-loom-3-0-review, question 3). The runner's reply endpoint and an agent's intake are the only listeners, and neither is the author's to choose (R-APP-016). loom-specification says that the eight agents with routes change when they move to 3.0, and stay on 2.0 until then.

The intake is not the server of S1 to S4. An agent is started with the address it takes its item on, `--channel-listen`, the runner's reply endpoint in its bindings, its root, and the key it signs with (R-RUN-007; loom-specification's eng03-loom-3-0-architecture, "What an agent is started with"). It takes the item as its seed, sends the reply when the run ends, sends it again until it is taken, and exits 0 (R-RUN-008). srd023-the-run R10 states caramel-oxide's side of it. A server built for S1 to S4 would build none of this. The intake is built when kettle-corps, the runner, asks agents, and not in this epic.

So the seven agents that serve stay on air-apparent until their applications move to 3.0. Then a page calls the runner in place of the agent, and an observer becomes a program of its own.

<!-- section: stories -->
## The stories

Table 7: The stories of ep008-the-applications-run.

| story | rows | points | status |
| --- | --- | ---: | --- |
| st045-the-applications-spec | the SRDs for the rows that are built | 2 | agreed |
| st046-the-loader-reads-the-applications | L1, L3, L4, L5 | 5 | agreed |
| st047-the-rest-client-and-compose-widened | C1, C2, C3, C4, P1, P2 | 4 | agreed |
| st048-data-words-and-the-models-inputs | D1, D2, D3, D4, M1, M2 | 5 | agreed |
| st049-the-ollama-provider-granite-and-max-duration | M3, M4 (granite), M5 | 2 | agreed |
| st051-requests-run-machines | S7 | 2 | agreed |
| st052-the-request-words-and-cohere | D5 to D11, C8, M4 (cohere), M6 | 5 | agreed |
| st050-serve-and-await | S1 to S5, L6, L7, L8, S10 | 5 | retired |
| st053-the-monitor-and-the-observers | S8, S9, C5, C6, C7 | 5 | retired |

25 points in all: part one, st045 to st049, is 18, and part two, st051 and st052, is 7. A story's points are whole, so st046 and st052 round 4.5 up, st047 3.5, and st051 1.5. The list's 34.5 points come to 21 that are built.

The clean forms are three issues, one in each application: writing-manager for L2, loom-examples for L6 and L7, and cohere-demo-private for L7. Each is merged before the story that compares the agent it changes.

<!-- section: not-stated -->
## What no document states

Only a run of air-apparent shows these, and st045 writes those that are built into the SRDs, with the run that showed each:

- the grammar of expansion, and that machine and profile files are not expanded (L1);
- compose's slot `{{ json name }}` and its input `$.` (P1, P2);
- `user_prompt_from`, and `answer_only` beyond its name (M2);
- the exact steps of the parser profiles (M4);
- Cohere's text selector's filter and `text_required` (M6).

What is not built needs no statement: `tools:` with no value (L6), what `max_request_bytes: 0` means (C7), `monitor_proxy` and `redirect` (S9), and what `--validate-config` checks of a `machine_request` (S6).

<!-- section: load-comparison -->
## The load comparison

`cargo xtask applications` sets the two engines' loads of the 28 agents side by side (st046-the-loader-reads-the-applications R2.2). It runs where air-apparent and the three applications are checked out beside caramel-oxide. For each agent it takes both engines' `--validate-config` verdicts, first with every variable that the agent's files name unset and then with each set to the made-up value `made-up`, names the row of this document that caramel-oxide's first refusal falls under, and, where both accept, sets caramel-oxide's composed machine against `air-apparent --dump-config` by the names of its states and transitions. It then copies the files of an agent's set into a temporary directory, with a template's state removed, the profile's package renamed to one that no packages.yaml names, or the closing bracket of a flow sequence taken out, and takes both verdicts on each. A verdict reads files and sends no request, and no variable's value is printed (ep008-the-applications-run R1.5). The list of agents, with what each waits for, is xtask/src/applications/agents.tsv. The command fails where an agent that waits for nothing loads otherwise than on air-apparent with its variables unset, where a refusal of caramel-oxide falls under L1, L3, L4, or L5, where composed machines differ, or where a cut copy gets two verdicts.

The tables were taken on 2026-12-06, first with caramel-oxide at caramel-oxide#348's branch, which holds caramel-oxide#345 and caramel-oxide#347, and again at caramel-oxide#356's branch, which holds st047-the-rest-client-and-compose-widened's client and compose (caramel-oxide#354, caramel-oxide#355). They were taken again on 2026-12-07, as they stand here, at caramel-oxide#372's branch, which holds st048-data-words-and-the-models-inputs's data words and the model step's fields (caramel-oxide#368, caramel-oxide#369, caramel-oxide#370, caramel-oxide#371), with air-apparent v0.20261203.0 (commit e0345dbf6577), whose agent-core is every agent's core root, from the checkout at 07597beff76b; loom-examples at 9b1528d3eee5; writing-manager at e8418dfed969; and cohere-demo-private at b0a3fe154e4f. "waits" is "-" for an agent that loads the same today, or the story, or part two, whose rows it waits for. Each pair of verdicts and the column "same" read unset, then made up.

Table 8: The load comparison, 2026-12-07.

| agent | waits | variables | caramel-oxide | air-apparent | same | row | machine |
| --- | --- | --- | --- | --- | --- | --- | --- |
| loom-examples issue-orchestrator/agents/issue-orchestrator/profile.yaml | - | 0 | accepts, accepts | accepts, accepts | yes, yes | - | same |
| loom-examples issue-orchestrator/agents/work-issue/profile.yaml | - | 0 | accepts, accepts | accepts, accepts | yes, yes | - | same |
| cohere-demo-private agents/exporter/export-profile.yaml | - | 3 | accepts, refuses | accepts, accepts | yes, no | L8 | same |
| loom-examples chatbot-mesh/agents/rag-server/request-profile.yaml | - | 6 | accepts, refuses | accepts, refuses | yes, yes | L8 | same |
| loom-examples chatbot-mesh/datasets/arxiv-ingest/profile.yaml | - | 9 | accepts, refuses | accepts, refuses | yes, yes | ? | same |
| loom-examples chatbot-mesh/agents/corpus-ingest/profile.yaml | - | 7 | accepts, refuses | accepts, refuses | yes, yes | ? | same |
| loom-examples coding-agent/agents/work-executor/plan-profile.yaml | - | 1 | accepts, accepts | accepts, accepts | yes, yes | - | same |
| writing-manager agents/corpus-ingest/profile.yaml | - | 4 | accepts, accepts | accepts, accepts | yes, yes | - | same |
| writing-manager agents/catalog/knowledge-manager/corpus-ingest/profile.yaml | - | 2 | accepts, accepts | accepts, accepts | yes, yes | - | same |
| writing-manager agents/catalog/knowledge-manager/corpus-reader/profile.yaml | - | 0 | accepts, accepts | accepts, accepts | yes, yes | - | same |
| writing-manager agents/structure-rag/profile.yaml | - | 4 | accepts, refuses | accepts, refuses | yes, yes | ? | same |
| writing-manager agents/tells-rag/profile.yaml | - | 4 | accepts, refuses | accepts, refuses | yes, yes | ? | same |
| writing-manager agents/tightening-rag/profile.yaml | - | 4 | accepts, refuses | accepts, refuses | yes, yes | ? | same |
| writing-manager agents/voice-rag/profile.yaml | - | 4 | accepts, refuses | accepts, refuses | yes, yes | ? | same |
| cohere-demo-private agents/corpus-ingest/profile.yaml | - | 7 | accepts, refuses | accepts, refuses | yes, yes | ? | same |
| writing-manager agents/specialist-editor/profile.yaml | st049 | 6 | refuses, refuses | accepts, refuses | no, yes | L2 | - |
| writing-manager agents/specialist-editor/style/profile.yaml | st049 | 6 | refuses, refuses | accepts, refuses | no, yes | L2 | - |
| writing-manager agents/specialist-editor/tells/profile.yaml | st049 | 6 | refuses, refuses | accepts, refuses | no, yes | L2 | - |
| writing-manager agents/specialist-editor/voice/profile.yaml | st049 | 6 | refuses, refuses | accepts, refuses | no, yes | L2 | - |
| writing-manager agents/voice-critic/profile.yaml | st049 | 2 | refuses, refuses | accepts, accepts | no, no | L2 | - |
| writing-manager agents/workflow-orchestrator/profile.yaml | st049 | 0 | refuses, refuses | accepts, accepts | no, no | L2 | - |
| loom-examples chatbot-mesh/agents/chatbot/profile.yaml | part-two | 14 | refuses, refuses | accepts, refuses | no, yes | C6 | - |
| loom-examples chatbot-mesh/agents/observer/profile.yaml | part-two | 13 | refuses, refuses | accepts, refuses | no, yes | ? | - |
| loom-examples chatbot-mesh/agents/rag-server/profile.yaml | part-two | 6 | refuses, refuses | accepts, refuses | no, yes | L6 | - |
| cohere-demo-private agents/chatbot/profile.yaml | part-two | 16 | refuses, refuses | accepts, refuses | no, yes | L7 | - |
| cohere-demo-private agents/observer/profile.yaml | part-two | 19 | refuses, refuses | accepts, refuses | no, yes | ? | - |
| cohere-demo-private agents/rag-server/profile.yaml | part-two | 7 | refuses, refuses | accepts, refuses | no, yes | S3 | - |
| cohere-demo-private agents/exporter/profile.yaml | part-two | 2 | refuses, refuses | accepts, accepts | no, no | S3 | - |

The fifteen agents of st046, st047, and st048 load on both engines, with the same composed machines, and no refusal of caramel-oxide falls under a row that these stories built. The five of st046 and st047 are issue-orchestrator, work-issue, cohere-demo-private's export-profile, and loom-examples' rag-server request-profile and arxiv-ingest. The ten of st048 are loom-examples' corpus-ingest and work-executor's plan-profile, writing-manager's corpus-ingest, its knowledge-manager's corpus-ingest and corpus-reader, and its four agents of retrieval (structure-rag, tells-rag, tightening-rag, and voice-rag), and cohere-demo-private's corpus-ingest. Before st048 each was refused first at `llm_timeout` (M1) or `parse_structured` (D4), and now each gets air-apparent's verdicts: four accept with both sets of values, and six accept with their variables unset and are refused by both engines with made-up values, caramel-oxide at a `base_url` of `made-up` and air-apparent at a number field, which falls under no row ("?"). The other refusals fall under the rows of part two, and L2 under writing-manager's clean form, writing-manager#171. The six editors of writing-manager stay under st049 in "waits" until they load: each is refused first at L2. st049's rows, M3, M4's granite, and M5, are built (caramel-oxide#360, caramel-oxide#361), and so is st048's M2 (caramel-oxide#371), which five of the editors name with `answer_only` and `user_prompt_from`. With made-up values export-profile parts: caramel-oxide refuses the address `${EXPORTER_BIND_HOST:-127.0.0.1}:18120` with R-REST-002, since `made-up` is not loopback and the server carries no `allow_public_listener`, and air-apparent accepts it. That is the address rule, L8, which ep008 does not build, and caramel-oxide's refusal is the one that Loom 2.0 states. With made-up values both engines refuse request-profile and arxiv-ingest: caramel-oxide at the same address rule and at a `base_url` of `made-up`, and air-apparent at a number field. Most of air-apparent's refusals with made-up values are a number field that takes the text `made-up`.

Table 9: The cut copies, 2026-12-07.

| cut copy | of | caramel-oxide | air-apparent | same |
| --- | --- | --- | --- | --- |
| an uncut copy | loom-examples issue-orchestrator/agents/issue-orchestrator/profile.yaml | accepts | accepts | yes |
| a template's state removed | loom-examples chatbot-mesh/agents/corpus-ingest/profile.yaml | refuses | refuses | yes |
| an unknown package | loom-examples chatbot-mesh/agents/corpus-ingest/profile.yaml | refuses | refuses | yes |
| a broken flow sequence | loom-examples issue-orchestrator/agents/issue-orchestrator/profile.yaml | refuses | refuses | yes |

The uncut copy loads as the agent does, so the copies hold every file that a verdict reads. Each cut is refused by both engines: a template's state removed with R-MACH-011 on caramel-oxide and a transition into a state that is not declared on air-apparent, the unknown package as a reference that leads nowhere on caramel-oxide and a missing file under `/packages/` on air-apparent, and the broken flow sequence as text that is not YAML on both. Both cuts of corpus-ingest are judged before its compensation (C4), which st047 builds, so caramel-oxide's first refusal is the cut's own.

<!-- field: references -->
## References

- docs/specs/epics/ep008-the-applications-run.md
- docs/specs/stories/st045-the-applications-spec.md
- docs/specs/software-requirements/srd023-the-run.md
- docs/specs/software-requirements/srd024-the-tool-kinds.md
- mesh-intelligence/loom-specification: docs/engineering/eng02-loom-3-0-language.md, eng03-loom-3-0-architecture.md, eng04-loom-3-0-review.md
- mesh-intelligence/caramel-oxide#323

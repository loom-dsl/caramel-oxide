<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Statement coverage of the config-format references

We map each format reference under
`agent-core/docs/specs/config-formats/` onto the statement database in
`spec/language.yaml`. Each row of a table takes one verdict: covered
names the statement ids that state the rule; gap names an area the
coverage-pass epic tracks; detail marks engine or repository behavior the
language deliberately does not state. A coverage row changes in the same
pull request that changes the feature (eng10). The jurist charter format
(`cfg-jurist-charter-format`) describes repository audit tooling, not the
language, and carries no table.

Table 1: cfg-machine-format.

| Area | Verdict | Where |
|---|---|---|
| kind and schema_version header | covered | R-INTRO-003, R-INTRO-004 |
| Body or one adopting compose entry | covered | R-MODEL-001 |
| name; states and transitions as sequences | covered | R-MACH-001 |
| Only a machine runs; open templates compose | covered | R-MACH-003 |
| No imports or expand on a machine | covered | R-MACH-004 |
| compose entry keynames | covered | R-MODEL-004 |
| Composition semantics, depth four | covered | R-MODEL-005 |
| Transition keynames: action, $tool, label; no-action moves | covered | R-MACH-011 |
| budget keynames and defaults | covered | R-MACH-013 |
| states and signals long forms; run_status; terminal_states against run_status | covered | R-MACH-012 |
| summary_signal, resume_signal, suspension | covered | R-MACH-014 |
| Exhaustiveness: every awaited signal emittable, every emitted signal handled | covered | R-MACH-015 |
| on_failure: required loop-signal routes; rollback of a failed run | covered | R-MACH-025, R-RUN-006 |
| data_driven_iteration: for_each, item binding, body, join, trust boundary | covered | R-MACH-016, R-MACH-017 |
| data_driven_iteration: for_each.dispatch, the per-element action table | covered | R-MACH-018 |
| data_driven_iteration: dispatch over a parse_calls call list | covered | R-MACH-019 |
| data_driven_iteration: for_each.order, sequence contracts over dispatch kinds | covered | R-MACH-020 |
| result_expectations: expect grammar, refinement vocabulary, output-type relation | covered | R-MACH-021 |
| result_expectations: otherwise signal routing and the mismatch report | covered | R-MACH-022 |
| result_expectations: evaluation, quarantine, and release at run time | covered | R-MACH-023 |
| result_expectations: per-element expectations on for_each and join accounting | covered | R-MACH-024 |
| command_state_step_labels; $from resolution and type check | covered | R-MACH-009 |
| state_scoped_dynamic_dispatch: the $tool validity rule | covered | R-MACH-010 |
| metric_labels, pipeline_diagram, view_tags, presentation views | detail | observability presentation, not language |

Table 2: cfg-agent-profile-format.

| Area | Verdict | Where |
|---|---|---|
| kind and schema_version header | covered | R-INTRO-003, R-INTRO-004 |
| name and machine required | covered | R-PROF-001 |
| action_channels entries and transports | covered | R-PROF-005, R-APP-018, R-MODEL-006 |
| Channel arrivals wired: push handled initially, pull received | covered | R-PROF-004 |
| tools, tool_declarations, tool_config_dirs lists | covered | R-PROF-007 |
| rest_definitions, rest_config_dirs | covered | R-REST-001 |
| directory, libraries, path resolution | covered | R-PROF-007, R-PROF-008 |
| assurance: static handoffs | covered | R-PROF-009 |

Table 3: cfg-tool-declaration-format and cfg-tool-selection-format.

| Area | Verdict | Where |
|---|---|---|
| kind and schema_version headers | covered | R-INTRO-003, R-INTRO-004 |
| expand names its fragment | covered | R-MODEL-002 |
| unit, imports, override, fragment params grammar | covered | R-TOOL-005, R-MODEL-002, R-MACH-008 |
| Selection: a list of names, each matching a declaration | covered | R-PROF-007 |
| name, category, visibility | covered | R-TOOL-006 |
| signature: input, per-signal emits, Message and type parameters | covered | R-TOOL-001, R-TOOL-003 |
| types: the schema subset, unit-qualified names | covered | R-TOOL-002 |
| contract, side_effects, reversibility, undo, receipts | covered | R-TOOL-007, R-TOOL-008 |
| approvals: builtin.Approved handles | covered | R-TOOL-011 |
| phases: declared and derived $tool states, and the dump | covered | R-TOOL-010 |
| errors, metrics, relationships | detail | authoring guidance the statements do not bind |
| builtin init and config | covered | R-TOOL-006 |
| exec binary, args, argv; exit codes and declared outcomes | covered | R-TOOL-009 |
| document_resource_config, child_agent_config | detail | tool-family configuration |

Table 4: cfg-rest-tool-format.

| Area | Verdict | Where |
|---|---|---|
| kind and schema_version header | covered | R-INTRO-003, R-INTRO-004 |
| Client grammar: base, resources, operations, status to signal | covered | R-REST-001 |
| Server grammar: address, endpoints, signal, machine_request | covered | R-REST-002 |
| Fragments and library imports for REST units | covered | R-TOOL-005, R-PROF-008 |
| Timeout envelope, retries, auth configuration | detail | engine policy under the dispatch contract |

Table 5: cfg-llm-config-format.

| Area | Verdict | Where |
|---|---|---|
| kind and schema_version header | covered | R-INTRO-003, R-INTRO-004 |
| Dialect grammar: request shape, response paths, failure mapping | covered | R-MODEL-007 |
| provider_behavior, per-model files | detail | provider adapters behind one grammar |

Table 6: cfg-channel-schema-format.

| Area | Verdict | Where |
|---|---|---|
| Declares kind channel-schema | covered | R-APP-011 |
| Schema body: the JSON Schema subset | covered | R-TOOL-004 |
| Message fit at load: the arrival, receive, and channel words typed by the schema | covered | R-TOOL-003 |

Table 7: cfg-runtime-contract.

| Area | Verdict | Where |
|---|---|---|
| Every action one exchange; outcomes per transport | covered | R-MODEL-006 |
| Workspace binding and survival | covered | R-LCM-001, R-LCM-002 |
| Population rules | covered | R-POP-001 to R-POP-004 |
| Run loop: budget, lookup, final state, step log, checkpoint | covered | R-RUN-001 |
| Startup sequence, refusal to start on a failed check | covered | R-RUN-002 |
| Process result and termination contract, exit codes | covered | R-RUN-003 |
| Nested machines, child agent boundaries | covered | R-RUN-004 |
| Chain budget: hop count, seeding, exhaustion | covered | R-RUN-005 |
| Suspension and resume | covered | R-MACH-014 |
| Reserved engine signals across families | covered | R-MACH-005 to R-MACH-007 |
| config_file_layout, container layout, operator paths | detail | deployment, not language |

Table 8: cfg-tool-authoring-standard.

| Area | Verdict | Where |
|---|---|---|
| Required contract sections | detail | authoring guidance; the enforced fields are R-TOOL-007 |
| Rollback model: receipts, undo by the same tool | covered | R-TOOL-008 |
| Categories, good-tool rules, anti-patterns, workflow | detail | authoring guidance |

No gap remains: exec outcomes closed the last one (#378). The machine
grammar, data-driven iteration, typed tools and messages, declarations
and selection, contracts and undo, REST grammar, model configuration,
runtime contract, reserved signals, and reference forms are covered.

---
id: test-rel99.0-fixture-sweep
title: The fixture sweep over Loom 2.0.0's static statements
release: "99.0"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: overview -->
## Overview

The fixture set is every acceptance entry with `assertion: fixture` of an active static statement of v2.0/language.yaml at loom-specification/v2.0.0, that is, a statement whose target is specification or processor and that carries no `status: retired` (srd018-the-verdict R6.1). 51 statements carry such entries, 45 binding the specification and 6 the processor, and their entries name 203 fixture files, 60 with verdict valid and 143 with verdict invalid. Every one of the 203 lies under fixtures/specification/, and no file is named by two entries. The 8 retired statements and the 11 fixture files under fixtures/retired/ are outside the set, and so are the 69 files under fixtures/units/, which fixtures reach by reference and no entry names.

Each fixture is the one entry document of its own declaration set, loaded as srd018-the-verdict R1 states: its references are followed, and a reference whose file the fixture tree lacks is an unresolved reference, reported and not a finding (R1.5). R-APP-011's two fixtures are each the schema a channel names rather than an application that names it, so each is named as an entry standing where a channel's schema goes, and its kind is held to that position as a reference's target is. A fixture's verdict reads against the findings that cite its owning statement, the statement whose acceptance names it. A fixture with verdict valid passes when its set is accepted with no finding citing that statement's id. A fixture with verdict invalid passes when its set is refused with at least one finding citing that statement's id. Findings citing other statements, and unresolved references, do not decide a fixture's verdict; the harness reports them. A statement passes when every fixture it names passes, and its results-file verdict is pass or fail accordingly (R6.2, R6.4). The entry's check name is recorded beside each case but not read as a rule, because language.yaml does not define it; the checks list says where in the statement text each name's meaning is read.

<!-- field: note | form: "tree" -->
## Note

- generated: "The statement and fixture lists below, and the counts, are generated from v2.0/language.yaml at loom-specification/v2.0.0 by a script over its `assertion: fixture` acceptance entries; the readings under checks and the gaps are written by hand. `verification` holds the yq queries that reproduce the counts."
- tags:
  1. integration
  1. conformance
- harness: The harness lands with caramel-oxide#106 and reads every fixture from the vendored copy of v2.0/, never from a loom-specification checkout or the network. Every path below is relative to that v2.0/ directory, as language.yaml writes it. Each case's test names the Rust function that sweeps one statement's fixtures (docs/constitutions/testing.yaml T3). The sweep proves srd018-the-verdict's coverage rather than a release's use case, so its function names carry the suite's prefix, fixture_sweep_, in place of T1's rel{NN}_{N}_uc{NNN}, and the suite traces requirement items of srd018-the-verdict instead of a use case. Its release is 99.0, the release srd018-the-verdict's index row names, because no numbered release in docs/road-map.yaml holds ft001-the-verdict yet. One case per statement, with that statement's fixtures listed in it, is the unit srd018-the-verdict R6.2 judges; one case per fixture would repeat the same reading 203 times. One more case, fixture-sweep-summary, sweeps the whole set and holds it to the counts below.
- specification:
  - repository: mesh-intelligence/loom-specification
  - tag: loom-specification/v2.0.0
  - commit: 00d15d1d378ac01b306269d736171d0921f52c2f
  - statements: v2.0/language.yaml
  - fixtures: v2.0/fixtures/
- verification:
  git -C <loom-specification checkout> show loom-specification/v2.0.0:v2.0/language.yaml > language.yaml
  yq '[.statements[] | select(.status != "retired" and (.target == "specification" or .target == "processor")) | select([.acceptance[] | select(.assertion == "fixture")] | length > 0)] | length' language.yaml   # 51
  yq '[.statements[] | select(.status != "retired" and (.target == "specification" or .target == "processor")) | .acceptance[] | select(.assertion == "fixture")] | length' language.yaml   # 203
  yq '[.statements[] | select(.status != "retired" and (.target == "specification" or .target == "processor")) | .acceptance[] | select(.assertion == "fixture") | .check] | unique | length' language.yaml   # 47
  yq '[.statements[] | select(.status != "retired" and (.target == "specification" or .target == "processor")) | select([.acceptance[] | select(.assertion == "fixture")] | length == 0)] | length' language.yaml   # 18

<!-- field: traces -->
## Traces

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: crates/caramel-oxide/tests/fixture_sweep.rs
- suite_command: cargo test -p caramel-oxide --test fixture_sweep
- case_command: cargo test -p caramel-oxide --test fixture_sweep <test>
- fixtures: the vendored copy of v2.0/ that caramel-oxide#103 lands, pinned to loom-specification/v2.0.0 (00d15d1)

<!-- field: preconditions -->
## Preconditions

- The vendored copy of v2.0/ (caramel-oxide#103) is present and matches loom-specification/v2.0.0 (00d15d1)
- The core crate, caramel-oxide, builds with the syntax, model, and check components (st006-syntax-and-model, st007-the-checker)
- The harness hands each fixture and every file its references reach to the core through the loading exchange (srd018-the-verdict R1.4); the core reads no file itself

<!-- field: coverage_notes -->
## Coverage notes

<!-- field: implemented_now | form: "tree" -->
### Implemented now

- counts:
  - statements: 51
  - specification_statements: 45
  - processor_statements: 6
  - fixtures: 203
  - valid_fixtures: 60
  - invalid_fixtures: 143
  - check_names: 47
  - fixtureless_statements: 18
- checks:
  1. - name: application_budgeted_cycles
     - statements:
       1. R-APP-005
     - fixtures: 6
     - meaning: "R-APP-005's cycle rule: every cycle of the emit and consume graph passes through a service that declares a budget, a request-reply or survey channel is an edge with no reverse edge, and a cycle of request-reply channels alone is refused whatever its budgets."
  1. - name: application_channel_attributes
     - statements:
       1. R-APP-010
     - fixtures: 5
     - meaning: R-APP-010's vocabularies for transport, reliability, and policy.rate_limit, and its refusal of a channel whose transport the processor does not run.
     - gap: gap-check-application_channel_attributes
  1. - name: application_channel_closure
     - statements:
       1. R-APP-004
     - fixtures: 3
     - meaning: "R-APP-004 whole: every declared channel has an emitting and a consuming service."
  1. - name: application_channel_listeners
     - statements:
       1. R-APP-016
     - fixtures: 6
     - meaning: "R-APP-016's listener rules: exactly one listener per pattern channel, listens naming only pattern channels the service emits or consumes, and a request-reply listener that is the replier."
  1. - name: application_channel_names
     - statements:
       1. R-APP-003
     - fixtures: 2
     - meaning: "R-APP-003 whole: every channel a service consumes or emits is declared under channels."
  1. - name: application_channel_patterns
     - statements:
       1. R-APP-015
     - fixtures: 2
     - meaning: R-APP-015's pattern vocabulary.
  1. - name: application_channel_shape
     - statements:
       1. R-APP-002
     - fixtures: 3
     - meaning: "R-APP-002 whole: channels a sequence of mappings with a unique lower-kebab id and a non-empty schema, consumes and emits naming no channel twice, and budget a positive integer."
  1. - name: application_instance_ranges
     - statements:
       1. R-APP-007
     - fixtures: 2
     - meaning: R-APP-007's bounds on instances.min and instances.max.
  1. - name: application_required_keynames
     - statements:
       1. R-APP-001
     - fixtures: 4
     - meaning: R-APP-001's required keynames of the application and of each service, its optional governance keynames, and services and roots never both.
  1. - name: application_scaled_listeners
     - statements:
       1. R-APP-017
     - fixtures: 2
     - meaning: "R-APP-017 whole: no instances.max above one on a request-reply, publish-subscribe, or survey listener."
  1. - name: application_topic_scaling
     - statements:
       1. R-APP-008
     - fixtures: 2
     - meaning: "R-APP-008 whole: no publish-subscribe consumer whose instances.max exceeds one."
  1. - name: channel_schema_body
     - statements:
       1. R-TOOL-004
     - fixtures: 3
     - meaning: "R-TOOL-004's first clause: a channel schema is an object schema written in R-TOOL-002's subset."
  1. - name: channel_schema_kind
     - statements:
       1. R-APP-011
     - fixtures: 2
     - meaning: "R-APP-011's first clause: the schema a channel names declares kind channel-schema."
  1. - name: compose_entry_shape
     - statements:
       1. R-MODEL-004
     - fixtures: 3
     - meaning: "R-MODEL-004 whole: a compose entry carries template, and an enter carries from and on."
  1. - name: compose_param_binding
     - statements:
       1. R-MODEL-005
     - fixtures: 3
     - meaning: "R-MODEL-005's binding rule: a template parameter is bound only by the entry's args, a passed-through $param, or its default, and a parameter nothing binds leaves the machine open."
  1. - name: document_kind_header
     - statements:
       1. R-INTRO-003
     - fixtures: 4
     - meaning: "R-INTRO-003 whole: kind and schema_version present, kind one of the eight kinds or the three deprecated machine kinds, and schema_version 1."
  1. - name: exec_outcomes
     - statements:
       1. R-TOOL-009
     - fixtures: 8
     - meaning: "R-TOOL-009's refusals: outcomes on a tool with no binary, a row signal the signature does not emit, an exit two rows name, a table without exactly one default, a row whose message the output cannot meet, and a precondition without ToolFailed."
  1. - name: expansion_names_fragment
     - statements:
       1. R-MODEL-002
     - fixtures: 2
     - meaning: "R-MODEL-002 whole: every expand entry names its fragment."
  1. - name: machine_body_keynames
     - statements:
       1. R-MACH-001
     - fixtures: 2
     - meaning: "R-MACH-001 whole: name required, and states and transitions sequences."
  1. - name: machine_body_or_adoption
     - statements:
       1. R-MODEL-001
     - fixtures: 4
     - meaning: "R-MODEL-001 whole: a body of states and transitions, or exactly one compose entry without enter that the machine adopts."
  1. - name: machine_budget
     - statements:
       1. R-MACH-013
     - fixtures: 4
     - meaning: R-MACH-013's first sentence, the five budget limits and nothing else, and its last, the refusal of BudgetExhausted transitions that cycle through working states.
  1. - name: machine_call_dispatch
     - statements:
       1. R-MACH-019
     - fixtures: 3
     - meaning: "R-MACH-019's first sentence: a for_each over parse_calls dispatches on tool, its actions keys equal the word's tools, and each row runs the tool its key names."
  1. - name: machine_exhaustiveness
     - statements:
       1. R-MACH-015
     - fixtures: 4
     - meaning: "R-MACH-015 whole, checked against the selected tools: every awaited signal can arrive, and every emitted signal is routed unless the entered state is final."
  1. - name: machine_expect
     - statements:
       1. R-MACH-021
     - fixtures: 5
     - meaning: "R-MACH-021's refinement rules: the refinement vocabulary, no selector in a refinement, and every where path present in a decided output type."
  1. - name: machine_expect_for_each
     - statements:
       1. R-MACH-024
     - fixtures: 3
     - meaning: "R-MACH-024's first two sentences: every where path present in each dispatched row's output type, and otherwise.signal named in continue_on, abort_on, or fail_on."
  1. - name: machine_expect_routing
     - statements:
       1. R-MACH-022
     - fixtures: 4
     - meaning: "R-MACH-022's first sentence: otherwise.signal declared, not an engine signal, and routed from next."
  1. - name: machine_failure_policy
     - statements:
       1. R-MACH-025
     - fixtures: 4
     - meaning: "R-MACH-025's first two sentences: on_failure holds its two booleans and nothing else, and require_routes routes CommandError and BudgetExhausted and runs no action into a final state."
  1. - name: machine_for_each
     - statements:
       1. R-MACH-016
     - fixtures: 9
     - meaning: "R-MACH-016 whole: items a selector, max_concurrency with parallel only, a continue_on signal, partial under collect_all, join signals declared and routed, and body a selector into the bound element."
  1. - name: machine_for_each_dispatch
     - statements:
       1. R-MACH-018
     - fixtures: 7
     - meaning: "R-MACH-018's static rules: action or dispatch, never both; field an enum equal to the actions keys both ways; each row a selected tool, never $tool; and every dispatched signal in the failure policy."
  1. - name: machine_for_each_order
     - statements:
       1. R-MACH-020
     - fixtures: 5
     - meaning: "R-MACH-020's static rules: order only with dispatch, pairs of two distinct actions keys, and refused declared and routed."
  1. - name: machine_reuses_by_composition
     - statements:
       1. R-MACH-004
     - fixtures: 2
     - meaning: "R-MACH-004 whole: no imports or expand on a machine."
  1. - name: machine_run_signals
     - statements:
       1. R-MACH-014
     - fixtures: 3
     - meaning: "R-MACH-014 whole: summary_signal and resume_signal name declared signals."
  1. - name: machine_states
     - statements:
       1. R-MACH-012
     - fixtures: 5
     - meaning: "R-MACH-012 whole: unique names, initial and terminal states declared, and run_status exactly on terminal states."
  1. - name: machine_transitions
     - statements:
       1. R-MACH-011
     - fixtures: 6
     - meaning: "R-MACH-011 whole: state, signal, and next declared; one transition per state and signal; an actionless transition only into a terminal state; a label with no dot; and summary only with an action."
  1. - name: model_dialect
     - statements:
       1. R-MODEL-007
     - fixtures: 6
     - meaning: "R-MODEL-007 whole: a lowercase-kebab unit, a provider_name, one POST request with a rooted path, and no other keyname."
  1. - name: param_reference
     - statements:
       1. R-MACH-008
     - fixtures: 3
     - meaning: "R-MACH-008's refusals: a reference to an undeclared parameter, and a reference outside a scalar value."
  1. - name: profile_action_channels
     - statements:
       1. R-PROF-005
     - fixtures: 5
     - meaning: "R-PROF-005 whole: the transport vocabulary, a channel on a network entry and none on a local one, and an action in one entry at most."
  1. - name: profile_closure
     - statements:
       1. R-TOOL-005
       1. R-PROF-007
       1. R-PROF-008
     - fixtures: 10
     - meaning: "Three statements over one profile's closure: R-PROF-007, every selected name declared; R-PROF-008, library roots declared, agent-core never declared, and no override under a root; and R-TOOL-005, the two import path forms, unique tool names, and an override that replaces an imported tool."
  1. - name: profile_required_keynames
     - statements:
       1. R-PROF-001
     - fixtures: 2
     - meaning: "R-PROF-001 whole: name and machine, each a non-empty string."
  1. - name: rest_client
     - statements:
       1. R-REST-001
     - fixtures: 7
     - meaning: "R-REST-001's rules: rest.version, declared profiles, the resource verbs, declared path parameters, side_effects on a state-changing operation, and confirmation on an irreversible one."
  1. - name: rest_server
     - statements:
       1. R-REST-002
     - fixtures: 4
     - meaning: "R-REST-002 whole: a loopback address unless allow_public_listener, a binding per endpoint, and no two endpoints on one method and path."
  1. - name: tool_contract
     - statements:
       1. R-TOOL-007
       1. R-TOOL-008
     - fixtures: 7
     - meaning: "Two statements: R-TOOL-007's classification and strategy vocabularies, the strategies each classification and an exec tool may use; and R-TOOL-008's first clause, a reversible tool that mutates state declares an undo that consumes its receipt."
     - gap: gap-check-tool_contract
  1. - name: tool_fields
     - statements:
       1. R-TOOL-006
     - fixtures: 4
     - meaning: R-TOOL-006's vocabularies for type and visibility, and its refusal of a builtin with no init when it loads.
     - gap: gap-builtin-vocabulary
  1. - name: tool_signature
     - statements:
       1. R-TOOL-001
       1. R-TOOL-011
     - fixtures: 9
     - meaning: "Two statements: R-TOOL-001's signature rules, an input and typed emits, type naming, one level of generic binding, arity, signature.output refused, and a model word's input; and R-TOOL-011's last sentence, an approval input conforms only to an approval whose type conforms to T."
  1. - name: types_schema
     - statements:
       1. R-TOOL-002
     - fixtures: 10
     - meaning: "R-TOOL-002 whole: the closed schema subset, its six types, references with no sibling keyword, declared parameters, and the discriminated union's rules."
  1. - name: yaml_mapping
     - statements:
       1. R-INTRO-001
     - fixtures: 2
     - meaning: "R-INTRO-001 whole: one YAML document whose root is a mapping."
  1. - name: yaml_purity
     - statements:
       1. R-INTRO-005
     - fixtures: 2
     - meaning: "R-INTRO-005 whole: no anchor, alias, or merge key."

<!-- field: remaining | form: "typed table" -->
### Remaining

| id | title | issue | settled_by | gap | statements | fixtures |
| --- | --- | --- | --- | --- | --- | --- |
| gap-fixtureless | The 18 static statements that carry no fixture | https://github.com/mesh-intelligence/loom-specification/issues/32 | srd018-the-verdict R6.3 | "These 18 active static statements, 1 binding the specification and 17 the processor, carry no `assertion: fixture` entry at the tag. Their evidence is Go tests, `rig` and `go_test` entries the clean room forbids reading, and R-MACH-007 also carries a `pending` entry. The sweep claims no verdict for them, and the results file reports each as pending in the specification. Each needs a valid and an invalid fixture, or a statement of why it can have none. One issue may file each member, addressed as gap-fixtureless/\u003cstatement id\u003e." | [R-INTRO-002, R-INTRO-004, R-APP-012, R-APP-018, R-APP-019, R-PROF-004, R-PROF-006, R-MACH-003, R-MACH-005, R-MACH-006, R-MACH-007, R-MACH-009, R-MACH-010, R-TOOL-003, R-PROF-009, R-TOOL-010, R-CONF-001, R-MODEL-006] |  |
| gap-declaration-set | What one declaration set holds, and discovery | https://github.com/mesh-intelligence/loom-specification/issues/33 | srd018-the-verdict R1.1, R1.2 | "No statement defines what a processor loads together as one declaration set. R-INTRO-004 holds an application-profile found by discovery to its kind, and no statement says what discovery is. R-PROF-007 and R-REST-001 name tool_config_dirs and rest_config_dirs directories without saying which of their files a processor reads. srd018 settles both for caramel-oxide: a set is the named files, the YAML files beneath named directories, and every document their references reach, and a directory a profile names contributes its files as a named directory does." |  |  |
| gap-missing-references | Fixtures that name files the fixture tree lacks | https://github.com/mesh-intelligence/loom-specification/issues/34 | srd018-the-verdict R1.5, R4.3 | "No statement requires a file a reference names to exist, and 48 of the 203 fixtures, 17 of them valid, name files the fixture tree at the tag does not hold: the service sources and channel schemas of the application-profile fixtures, document-kind/valid.yaml's machine.yaml and tools.yaml, and others listed below. srd018 makes each an unresolved reference, reported and not a finding, with the rest of the set still checked, and `caramel check` exits 2 on it. The list is every scalar ending in .yaml or .yml in a fixture that resolves, against the fixture's directory, to no file at the tag, library paths under /opt/ aside." |  | [fixtures/specification/application-budgets/cycle-avoiding-budget.yaml, fixtures/specification/application-budgets/request-reply-budgeted.yaml, fixtures/specification/application-budgets/request-reply-only-cycle.yaml, fixtures/specification/application-budgets/request-reply-side-effect.yaml, fixtures/specification/application-budgets/unbudgeted-cycle.yaml, fixtures/specification/application-budgets/valid.yaml, fixtures/specification/application-channel-attributes/bad-rate-limit.yaml, fixtures/specification/application-channel-attributes/unimplemented-transport.yaml, fixtures/specification/application-channel-attributes/unknown-reliability.yaml, fixtures/specification/application-channel-attributes/unknown-transport.yaml, fixtures/specification/application-channel-attributes/valid.yaml, fixtures/specification/application-channel-names/undeclared-channel.yaml, fixtures/specification/application-channel-names/valid.yaml, fixtures/specification/application-channels/duplicate-channel.yaml, fixtures/specification/application-channels/negative-budget.yaml, fixtures/specification/application-channels/valid.yaml, fixtures/specification/application-closure/orphan-emit.yaml, fixtures/specification/application-closure/unfed-consumer.yaml, fixtures/specification/application-closure/valid.yaml, fixtures/specification/application-instance-ranges/max-below-min.yaml, fixtures/specification/application-instance-ranges/valid.yaml, fixtures/specification/application-keynames/governance.yaml, fixtures/specification/application-keynames/services-and-roots.yaml, fixtures/specification/application-keynames/valid.yaml, fixtures/specification/application-listeners/listener-off-channel.yaml, fixtures/specification/application-listeners/listens-without-pattern.yaml, fixtures/specification/application-listeners/missing-listener.yaml, fixtures/specification/application-listeners/requester-listens.yaml, fixtures/specification/application-listeners/two-listeners.yaml, fixtures/specification/application-listeners/valid.yaml, fixtures/specification/application-patterns/unknown-pattern.yaml, fixtures/specification/application-patterns/valid.yaml, fixtures/specification/application-scaled-listeners/scaled-listener.yaml, fixtures/specification/application-scaled-listeners/valid.yaml, fixtures/specification/application-topic-scaling/scaled-topic-consumer.yaml, fixtures/specification/application-topic-scaling/valid.yaml, fixtures/specification/document-kind/missing-kind.yaml, fixtures/specification/document-kind/valid.yaml, fixtures/specification/document-kind/wrong-version.yaml, fixtures/specification/expansion-fragment/named.yaml, fixtures/specification/expansion-fragment/unnamed.yaml, fixtures/specification/profile-action-channels/duplicate-action.yaml, fixtures/specification/profile-action-channels/local-with-channel.yaml, fixtures/specification/profile-action-channels/network-without-channel.yaml, fixtures/specification/profile-action-channels/unknown-transport.yaml, fixtures/specification/profile-action-channels/valid.yaml, fixtures/specification/profile-keynames/invalid.yaml, fixtures/specification/profile-keynames/valid.yaml] |
| gap-node-path | The form of a node path | https://github.com/mesh-intelligence/loom-specification/issues/35 | srd018-the-verdict R2.4 | "loom-specification's st010-fixtures-name-their-findings, to_be_agreed at the tag, asks each invalid fixture to name the path within the document to the node it refuses, and no document at the tag gives that path a form. srd018 states caramel-oxide's form: the keynames and 0-based indices from the document's root, the root's path empty." |  |  |
| gap-span-convention | How a finding's span is counted | https://github.com/mesh-intelligence/loom-specification/issues/36 | srd018-the-verdict R2.3 | No statement fixes how a finding's location is counted. srd018 counts lines and columns from 1, columns in Unicode scalar values, with the end just after the node's last character. Another engine may count otherwise, and the differential suite's adapter maps between the two. |  |  |
| gap-syntax-error-statement | The statement a YAML syntax error breaks | https://github.com/mesh-intelligence/loom-specification/issues/37 | srd018-the-verdict R1.6 | "No statement says which statement text that does not parse as YAML, or a stream of several documents, breaches. srd018 assigns both to R-INTRO-001, its span where the parser stopped or the second document begins. No fixture at the tag exercises either: all 203 parse, and none holds a second document." |  |  |
| gap-results-format | The results format | https://github.com/mesh-intelligence/loom-specification/issues/38 | srd018-the-verdict R6.4 | "loom-specification's st005-the-results-format is to_be_agreed at the tag and ships no schema or validator, so caramel-oxide's results file follows that story's R1.1 fields until it does: the specification release, the engine and its release, and per active statement a verdict, pass, fail, not implemented, or pending in the specification, with the fixtures behind it." |  |  |
| gap-agent-core-root | The agent-core library root | https://github.com/mesh-intelligence/loom-specification/issues/39 | srd018-the-verdict R1.3 | R-PROF-008 makes agent-core the implicit root of the standard library, and nothing at the tag holds that library's contents or says whether --library agent-core=<path> may override an implicit root. caramel-oxide ships no standard library, and a path under /opt/agent-core/ resolves only when --core-root or --library names a directory for it. No active fixture imports from that root. |  |  |
| gap-verdict-scope | What a fixture's verdict covers | https://github.com/mesh-intelligence/loom-specification/issues/40 | srd018-the-verdict R6.2 | "R-CONF-001 asks a processor to accept every valid fixture file and reject every invalid one, and the fixtures at the tag cannot all hold under that whole-file reading: root-mapping/valid.yaml, valid for R-INTRO-001, declares no kind, which R-INTRO-003's document-kind/missing-kind.yaml holds invalid. srd018 reads each verdict against the owning statement's findings, the reading this suite applies." |  |  |
| gap-check-names | Check names the specification does not define | https://github.com/mesh-intelligence/loom-specification/issues/41 | srd018-the-verdict R6.2 | Each fixture entry names a check, 47 names in all, and language.yaml defines none of them; their meaning lives in agent-core's Go, which the clean room forbids reading. This suite reads each name's meaning from the statement text instead, in the checks list. Each fixture also names only a verdict, not the finding it expects. loom-specification's st010-fixtures-name-their-findings R1.1 and R1.2, to_be_agreed at the tag, would close both. |  |  |
| gap-builtin-vocabulary | Builtin words and types no statement lists | https://github.com/mesh-intelligence/loom-specification/issues/42 |  | The fixtures name builtin words and types that no statement lists. Valid fixtures build builtin tools from the inits normalize_vector, parse_response, read_resource, and write_resource, and units they reach add parse_calls and start_service. R-TOOL-006 refuses a builtin whose init the processor does not provide before the run without saying which inits a processor provides, and R-TOOL-007 lets a builtin's undo strategy name its own undo implementation without listing them. units/parse-calls/declarations.yaml types a message builtin.Rejection, which no statement names, while R-TOOL-001 admits builtin.<Name> types without listing them. The sweep reads R-TOOL-006's provided-init clause as binding the start of a run, not the static check, so a valid fixture's builtin draws no R-TOOL-006 finding for an init caramel-oxide does not yet provide. |  |  |
| gap-check-application_channel_attributes | A verdict that rests on the reference implementation's transports | https://github.com/mesh-intelligence/loom-specification/issues/43 |  | "R-APP-010 refuses a channel whose transport the processor does not run, and says the reference implementation runs rest alone. unimplemented-transport.yaml declares a ws channel and is invalid, so its verdict is a property of the reference implementation, not of the language: a processor that runs ws would accept it. The sweep holds caramel-oxide to the same transport set, rest alone, so the fixture reads invalid." |  |  |
| gap-check-tool_contract | Which undo consumes a receipt | https://github.com/mesh-intelligence/loom-specification/issues/44 |  | R-TOOL-008 requires a reversible tool whose effects mutate state to declare an undo that consumes its receipt, and says neither which side_effects kinds mutate state nor which undo strategies consume a receipt. The fixture pair differs only in its undo strategy, file_snapshot_restore in receipt-backed.yaml and noop in reversible-without-receipt-undo.yaml, so the sweep can read noop as consuming no receipt and filesystem_write as a mutation, and nothing beyond that pair. |  |  |

<!-- field: test_cases -->
## Test cases

<!-- case: fixture-sweep-R-INTRO-001 -->
### fixture-sweep-R-INTRO-001

<!-- field: test -->
#### Test

fixture_sweep_r_intro_001

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-INTRO-001
- target: specification
- check: yaml_mapping
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/root-mapping/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/root-mapping/invalid.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-INTRO-001 in its valid fixture's set
- a finding cites R-INTRO-001 in its invalid fixture's set
- R-INTRO-001 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-INTRO-003 -->
### fixture-sweep-R-INTRO-003

<!-- field: test -->
#### Test

fixture_sweep_r_intro_003

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-INTRO-003
- target: specification
- check: document_kind_header
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/document-kind/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/document-kind/missing-kind.yaml
  1. - verdict: invalid
     - path: fixtures/specification/document-kind/unknown-kind.yaml
  1. - verdict: invalid
     - path: fixtures/specification/document-kind/wrong-version.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-INTRO-003 in its valid fixture's set
- a finding cites R-INTRO-003 in the set of each of its 3 invalid fixtures
- R-INTRO-003 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-INTRO-005 -->
### fixture-sweep-R-INTRO-005

<!-- field: test -->
#### Test

fixture_sweep_r_intro_005

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-INTRO-005
- target: specification
- check: yaml_purity
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/yaml-purity/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/yaml-purity/anchors.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-INTRO-005 in its valid fixture's set
- a finding cites R-INTRO-005 in its invalid fixture's set
- R-INTRO-005 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MODEL-001 -->
### fixture-sweep-R-MODEL-001

<!-- field: test -->
#### Test

fixture_sweep_r_model_001

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MODEL-001
- target: specification
- check: machine_body_or_adoption
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-composition/body.yaml
  1. - verdict: valid
     - path: fixtures/specification/machine-composition/adoption.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-composition/no-body-no-compose.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-composition/adoption-beside-another.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MODEL-001 in the set of any of its 2 valid fixtures
- a finding cites R-MODEL-001 in the set of each of its 2 invalid fixtures
- R-MODEL-001 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-APP-001 -->
### fixture-sweep-R-APP-001

<!-- field: test -->
#### Test

fixture_sweep_r_app_001

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-APP-001
- target: specification
- check: application_required_keynames
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/application-keynames/valid.yaml
  1. - verdict: valid
     - path: fixtures/specification/application-keynames/governance.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-keynames/invalid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-keynames/services-and-roots.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-APP-001 in the set of any of its 2 valid fixtures
- a finding cites R-APP-001 in the set of each of its 2 invalid fixtures
- R-APP-001 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-APP-002 -->
### fixture-sweep-R-APP-002

<!-- field: test -->
#### Test

fixture_sweep_r_app_002

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-APP-002
- target: specification
- check: application_channel_shape
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/application-channels/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-channels/duplicate-channel.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-channels/negative-budget.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-APP-002 in its valid fixture's set
- a finding cites R-APP-002 in the set of each of its 2 invalid fixtures
- R-APP-002 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-APP-003 -->
### fixture-sweep-R-APP-003

<!-- field: test -->
#### Test

fixture_sweep_r_app_003

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-APP-003
- target: specification
- check: application_channel_names
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/application-channel-names/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-channel-names/undeclared-channel.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-APP-003 in its valid fixture's set
- a finding cites R-APP-003 in its invalid fixture's set
- R-APP-003 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-APP-004 -->
### fixture-sweep-R-APP-004

<!-- field: test -->
#### Test

fixture_sweep_r_app_004

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-APP-004
- target: specification
- check: application_channel_closure
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/application-closure/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-closure/orphan-emit.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-closure/unfed-consumer.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-APP-004 in its valid fixture's set
- a finding cites R-APP-004 in the set of each of its 2 invalid fixtures
- R-APP-004 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-APP-005 -->
### fixture-sweep-R-APP-005

<!-- field: test -->
#### Test

fixture_sweep_r_app_005

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-APP-005
- target: specification
- check: application_budgeted_cycles
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/application-budgets/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-budgets/unbudgeted-cycle.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-budgets/cycle-avoiding-budget.yaml
  1. - verdict: valid
     - path: fixtures/specification/application-budgets/request-reply-budgeted.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-budgets/request-reply-side-effect.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-budgets/request-reply-only-cycle.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-APP-005 in the set of any of its 2 valid fixtures
- a finding cites R-APP-005 in the set of each of its 4 invalid fixtures
- R-APP-005 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-APP-007 -->
### fixture-sweep-R-APP-007

<!-- field: test -->
#### Test

fixture_sweep_r_app_007

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-APP-007
- target: specification
- check: application_instance_ranges
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/application-instance-ranges/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-instance-ranges/max-below-min.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-APP-007 in its valid fixture's set
- a finding cites R-APP-007 in its invalid fixture's set
- R-APP-007 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-APP-008 -->
### fixture-sweep-R-APP-008

<!-- field: test -->
#### Test

fixture_sweep_r_app_008

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-APP-008
- target: specification
- check: application_topic_scaling
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/application-topic-scaling/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-topic-scaling/scaled-topic-consumer.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-APP-008 in its valid fixture's set
- a finding cites R-APP-008 in its invalid fixture's set
- R-APP-008 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-APP-010 -->
### fixture-sweep-R-APP-010

<!-- field: test -->
#### Test

fixture_sweep_r_app_010

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-APP-010
- target: specification
- check: application_channel_attributes
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/application-channel-attributes/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-channel-attributes/unknown-transport.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-channel-attributes/unknown-reliability.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-channel-attributes/bad-rate-limit.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-channel-attributes/unimplemented-transport.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-APP-010 in its valid fixture's set
- a finding cites R-APP-010 in the set of each of its 4 invalid fixtures
- R-APP-010 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-APP-011 -->
### fixture-sweep-R-APP-011

<!-- field: test -->
#### Test

fixture_sweep_r_app_011

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-APP-011
- target: specification
- check: channel_schema_kind
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/channel-schema-kind/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/channel-schema-kind/wrong-kind.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-APP-011 in its valid fixture's set
- a finding cites R-APP-011 in its invalid fixture's set
- R-APP-011 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-APP-015 -->
### fixture-sweep-R-APP-015

<!-- field: test -->
#### Test

fixture_sweep_r_app_015

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-APP-015
- target: specification
- check: application_channel_patterns
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/application-patterns/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-patterns/unknown-pattern.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-APP-015 in its valid fixture's set
- a finding cites R-APP-015 in its invalid fixture's set
- R-APP-015 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-APP-016 -->
### fixture-sweep-R-APP-016

<!-- field: test -->
#### Test

fixture_sweep_r_app_016

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-APP-016
- target: specification
- check: application_channel_listeners
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/application-listeners/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-listeners/missing-listener.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-listeners/two-listeners.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-listeners/listener-off-channel.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-listeners/requester-listens.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-listeners/listens-without-pattern.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-APP-016 in its valid fixture's set
- a finding cites R-APP-016 in the set of each of its 5 invalid fixtures
- R-APP-016 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-APP-017 -->
### fixture-sweep-R-APP-017

<!-- field: test -->
#### Test

fixture_sweep_r_app_017

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-APP-017
- target: specification
- check: application_scaled_listeners
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/application-scaled-listeners/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/application-scaled-listeners/scaled-listener.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-APP-017 in its valid fixture's set
- a finding cites R-APP-017 in its invalid fixture's set
- R-APP-017 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-PROF-001 -->
### fixture-sweep-R-PROF-001

<!-- field: test -->
#### Test

fixture_sweep_r_prof_001

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-PROF-001
- target: specification
- check: profile_required_keynames
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/profile-keynames/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/profile-keynames/invalid.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-PROF-001 in its valid fixture's set
- a finding cites R-PROF-001 in its invalid fixture's set
- R-PROF-001 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-PROF-005 -->
### fixture-sweep-R-PROF-005

<!-- field: test -->
#### Test

fixture_sweep_r_prof_005

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-PROF-005
- target: specification
- check: profile_action_channels
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/profile-action-channels/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/profile-action-channels/network-without-channel.yaml
  1. - verdict: invalid
     - path: fixtures/specification/profile-action-channels/local-with-channel.yaml
  1. - verdict: invalid
     - path: fixtures/specification/profile-action-channels/duplicate-action.yaml
  1. - verdict: invalid
     - path: fixtures/specification/profile-action-channels/unknown-transport.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-PROF-005 in its valid fixture's set
- a finding cites R-PROF-005 in the set of each of its 4 invalid fixtures
- R-PROF-005 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-001 -->
### fixture-sweep-R-MACH-001

<!-- field: test -->
#### Test

fixture_sweep_r_mach_001

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-001
- target: specification
- check: machine_body_keynames
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-keynames/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-keynames/invalid.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-001 in its valid fixture's set
- a finding cites R-MACH-001 in its invalid fixture's set
- R-MACH-001 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-004 -->
### fixture-sweep-R-MACH-004

<!-- field: test -->
#### Test

fixture_sweep_r_mach_004

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-004
- target: specification
- check: machine_reuses_by_composition
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-reuse/composes.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-reuse/expands.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-004 in its valid fixture's set
- a finding cites R-MACH-004 in its invalid fixture's set
- R-MACH-004 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-008 -->
### fixture-sweep-R-MACH-008

<!-- field: test -->
#### Test

fixture_sweep_r_mach_008

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-008
- target: specification
- check: param_reference
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/param-reference/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/param-reference/undeclared.yaml
  1. - verdict: invalid
     - path: fixtures/specification/param-reference/mapping-name.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-008 in its valid fixture's set
- a finding cites R-MACH-008 in the set of each of its 2 invalid fixtures
- R-MACH-008 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-011 -->
### fixture-sweep-R-MACH-011

<!-- field: test -->
#### Test

fixture_sweep_r_mach_011

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-011
- target: specification
- check: machine_transitions
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-transitions/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-transitions/undeclared-next.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-transitions/duplicate-pair.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-transitions/bad-label.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-transitions/summary-without-action.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-transitions/actionless-into-working.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-011 in its valid fixture's set
- a finding cites R-MACH-011 in the set of each of its 5 invalid fixtures
- R-MACH-011 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-012 -->
### fixture-sweep-R-MACH-012

<!-- field: test -->
#### Test

fixture_sweep_r_mach_012

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-012
- target: specification
- check: machine_states
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-states/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-states/run-status-not-terminal.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-states/terminal-not-a-state.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-states/duplicate-state.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-states/initial-not-a-state.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-012 in its valid fixture's set
- a finding cites R-MACH-012 in the set of each of its 4 invalid fixtures
- R-MACH-012 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-013 -->
### fixture-sweep-R-MACH-013

<!-- field: test -->
#### Test

fixture_sweep_r_mach_013

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-013
- target: processor
- check: machine_budget
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-budget/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-budget/unknown-limit.yaml
  1. - verdict: valid
     - path: fixtures/specification/machine-budget/exhaustion-chain.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-budget/exhaustion-cycle.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-013 in the set of any of its 2 valid fixtures
- a finding cites R-MACH-013 in the set of each of its 2 invalid fixtures
- R-MACH-013 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-014 -->
### fixture-sweep-R-MACH-014

<!-- field: test -->
#### Test

fixture_sweep_r_mach_014

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-014
- target: specification
- check: machine_run_signals
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-run-signals/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-run-signals/undeclared-summary-signal.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-run-signals/undeclared-resume-signal.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-014 in its valid fixture's set
- a finding cites R-MACH-014 in the set of each of its 2 invalid fixtures
- R-MACH-014 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-015 -->
### fixture-sweep-R-MACH-015

<!-- field: test -->
#### Test

fixture_sweep_r_mach_015

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-015
- target: processor
- check: machine_exhaustiveness
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-exhaustiveness/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-exhaustiveness/emit-unrouted.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-exhaustiveness/transition-dead.yaml
  1. - verdict: valid
     - path: fixtures/specification/machine-exhaustiveness/valid-emit-into-final.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-015 in the set of any of its 2 valid fixtures
- a finding cites R-MACH-015 in the set of each of its 2 invalid fixtures
- R-MACH-015 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-016 -->
### fixture-sweep-R-MACH-016

<!-- field: test -->
#### Test

fixture_sweep_r_mach_016

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-016
- target: specification
- check: machine_for_each
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-for-each/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each/items-not-selector.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each/parallel-without-bound.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each/bound-in-sequential.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each/collect-all-without-partial.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each/join-signal-unrouted.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each/no-continue-signal.yaml
  1. - verdict: valid
     - path: fixtures/specification/machine-for-each/body.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each/body-other-label.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-016 in the set of any of its 2 valid fixtures
- a finding cites R-MACH-016 in the set of each of its 7 invalid fixtures
- R-MACH-016 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-018 -->
### fixture-sweep-R-MACH-018

<!-- field: test -->
#### Test

fixture_sweep_r_mach_018

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-018
- target: specification
- check: machine_for_each_dispatch
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-for-each-dispatch/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each-dispatch/action-and-dispatch.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each-dispatch/enum-value-unrouted.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each-dispatch/dispatch-key-dead.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each-dispatch/undeclared-tool.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each-dispatch/dispatched-signal-unrouted.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each-dispatch/tool-variable-value.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-018 in its valid fixture's set
- a finding cites R-MACH-018 in the set of each of its 6 invalid fixtures
- R-MACH-018 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-019 -->
### fixture-sweep-R-MACH-019

<!-- field: test -->
#### Test

fixture_sweep_r_mach_019

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-019
- target: specification
- check: machine_call_dispatch
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-call-dispatch/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-call-dispatch/row-runs-another-tool.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-call-dispatch/call-unrouted.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-019 in its valid fixture's set
- a finding cites R-MACH-019 in the set of each of its 2 invalid fixtures
- R-MACH-019 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-020 -->
### fixture-sweep-R-MACH-020

<!-- field: test -->
#### Test

fixture_sweep_r_mach_020

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-020
- target: specification
- check: machine_for_each_order
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-for-each-order/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each-order/order-without-dispatch.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each-order/undeclared-kind.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each-order/refused-unrouted.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-for-each-order/refused-undeclared.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-020 in its valid fixture's set
- a finding cites R-MACH-020 in the set of each of its 4 invalid fixtures
- R-MACH-020 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-021 -->
### fixture-sweep-R-MACH-021

<!-- field: test -->
#### Test

fixture_sweep_r_mach_021

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-021
- target: specification
- check: machine_expect
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-expect/valid-quarantine.yaml
  1. - verdict: valid
     - path: fixtures/specification/machine-expect/valid-soft.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-expect/where-outside-subset.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-expect/from-in-where.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-expect/where-field-absent.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-021 in the set of any of its 2 valid fixtures
- a finding cites R-MACH-021 in the set of each of its 3 invalid fixtures
- R-MACH-021 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-022 -->
### fixture-sweep-R-MACH-022

<!-- field: test -->
#### Test

fixture_sweep_r_mach_022

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-022
- target: specification
- check: machine_expect_routing
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-expect-routing/valid-route-to-failure.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-expect-routing/undeclared-signal.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-expect-routing/engine-signal.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-expect-routing/unrouted-signal.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-022 in its valid fixture's set
- a finding cites R-MACH-022 in the set of each of its 3 invalid fixtures
- R-MACH-022 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-024 -->
### fixture-sweep-R-MACH-024

<!-- field: test -->
#### Test

fixture_sweep_r_mach_024

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-024
- target: specification
- check: machine_expect_for_each
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-expect-for-each/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-expect-for-each/signal-not-in-policy.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-expect-for-each/row-lacks-path.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-024 in its valid fixture's set
- a finding cites R-MACH-024 in the set of each of its 2 invalid fixtures
- R-MACH-024 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MACH-025 -->
### fixture-sweep-R-MACH-025

<!-- field: test -->
#### Test

fixture_sweep_r_mach_025

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MACH-025
- target: specification
- check: machine_failure_policy
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/machine-failure-policy/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-failure-policy/unrouted-command-error.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-failure-policy/action-into-final.yaml
  1. - verdict: invalid
     - path: fixtures/specification/machine-failure-policy/unknown-field.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MACH-025 in its valid fixture's set
- a finding cites R-MACH-025 in the set of each of its 3 invalid fixtures
- R-MACH-025 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-TOOL-001 -->
### fixture-sweep-R-TOOL-001

<!-- field: test -->
#### Test

fixture_sweep_r_tool_001

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-TOOL-001
- target: specification
- check: tool_signature
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/tool-signature/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-signature/no-input.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-signature/model-word-no-input.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-signature/signal-without-message.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-signature/unknown-type.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-signature/nested-generic.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-signature/wrong-arity.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-signature/signature-output.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-TOOL-001 in its valid fixture's set
- a finding cites R-TOOL-001 in the set of each of its 7 invalid fixtures
- R-TOOL-001 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-TOOL-002 -->
### fixture-sweep-R-TOOL-002

<!-- field: test -->
#### Test

fixture_sweep_r_tool_002

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-TOOL-002
- target: specification
- check: types_schema
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/types-schema/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/types-schema/outside-subset.yaml
  1. - verdict: invalid
     - path: fixtures/specification/types-schema/unknown-json-type.yaml
  1. - verdict: invalid
     - path: fixtures/specification/types-schema/mixed-reference.yaml
  1. - verdict: invalid
     - path: fixtures/specification/types-schema/undeclared-parameter.yaml
  1. - verdict: valid
     - path: fixtures/specification/types-schema/union-valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/types-schema/union-root.yaml
  1. - verdict: invalid
     - path: fixtures/specification/types-schema/union-no-discriminator.yaml
  1. - verdict: invalid
     - path: fixtures/specification/types-schema/union-duplicate-value.yaml
  1. - verdict: invalid
     - path: fixtures/specification/types-schema/union-scalar-variant.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-TOOL-002 in the set of any of its 2 valid fixtures
- a finding cites R-TOOL-002 in the set of each of its 8 invalid fixtures
- R-TOOL-002 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-TOOL-004 -->
### fixture-sweep-R-TOOL-004

<!-- field: test -->
#### Test

fixture_sweep_r_tool_004

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-TOOL-004
- target: specification
- check: channel_schema_body
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/channel-schema-body/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/channel-schema-body/array-type.yaml
  1. - verdict: invalid
     - path: fixtures/specification/channel-schema-body/outside-subset.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-TOOL-004 in its valid fixture's set
- a finding cites R-TOOL-004 in the set of each of its 2 invalid fixtures
- R-TOOL-004 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-TOOL-005 -->
### fixture-sweep-R-TOOL-005

<!-- field: test -->
#### Test

fixture_sweep_r_tool_005

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-TOOL-005
- target: specification
- check: profile_closure
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/profile-closure/override.yaml
  1. - verdict: invalid
     - path: fixtures/specification/profile-closure/override-unimported.yaml
  1. - verdict: invalid
     - path: fixtures/specification/profile-closure/duplicate-tool.yaml
  1. - verdict: invalid
     - path: fixtures/specification/profile-closure/bad-import.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-TOOL-005 in its valid fixture's set
- a finding cites R-TOOL-005 in the set of each of its 3 invalid fixtures
- R-TOOL-005 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-TOOL-006 -->
### fixture-sweep-R-TOOL-006

<!-- field: test -->
#### Test

fixture_sweep_r_tool_006

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-TOOL-006
- target: specification
- check: tool_fields
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/tool-fields/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-fields/unknown-type.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-fields/unknown-visibility.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-fields/builtin-without-init.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-TOOL-006 in its valid fixture's set
- a finding cites R-TOOL-006 in the set of each of its 3 invalid fixtures
- R-TOOL-006 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-PROF-007 -->
### fixture-sweep-R-PROF-007

<!-- field: test -->
#### Test

fixture_sweep_r_prof_007

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-PROF-007
- target: specification
- check: profile_closure
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/profile-closure/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/profile-closure/unknown-selection.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-PROF-007 in its valid fixture's set
- a finding cites R-PROF-007 in its invalid fixture's set
- R-PROF-007 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-PROF-008 -->
### fixture-sweep-R-PROF-008

<!-- field: test -->
#### Test

fixture_sweep_r_prof_008

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-PROF-008
- target: specification
- check: profile_closure
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/profile-closure/library.yaml
  1. - verdict: invalid
     - path: fixtures/specification/profile-closure/undeclared-root.yaml
  1. - verdict: invalid
     - path: fixtures/specification/profile-closure/library-override.yaml
  1. - verdict: invalid
     - path: fixtures/specification/profile-closure/reserved-root.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-PROF-008 in its valid fixture's set
- a finding cites R-PROF-008 in the set of each of its 3 invalid fixtures
- R-PROF-008 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-TOOL-007 -->
### fixture-sweep-R-TOOL-007

<!-- field: test -->
#### Test

fixture_sweep_r_tool_007

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-TOOL-007
- target: specification
- check: tool_contract
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/tool-contract/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-contract/unknown-classification.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-contract/unknown-strategy.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-contract/strategy-wrong-classification.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-contract/exec-builtin-strategy.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-TOOL-007 in its valid fixture's set
- a finding cites R-TOOL-007 in the set of each of its 4 invalid fixtures
- R-TOOL-007 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-TOOL-008 -->
### fixture-sweep-R-TOOL-008

<!-- field: test -->
#### Test

fixture_sweep_r_tool_008

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-TOOL-008
- target: processor
- check: tool_contract
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/tool-contract/receipt-backed.yaml
  1. - verdict: invalid
     - path: fixtures/specification/tool-contract/reversible-without-receipt-undo.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-TOOL-008 in its valid fixture's set
- a finding cites R-TOOL-008 in its invalid fixture's set
- R-TOOL-008 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-TOOL-009 -->
### fixture-sweep-R-TOOL-009

<!-- field: test -->
#### Test

fixture_sweep_r_tool_009

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-TOOL-009
- target: processor
- check: exec_outcomes
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/exec-outcomes/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/exec-outcomes/undeclared-signal.yaml
  1. - verdict: invalid
     - path: fixtures/specification/exec-outcomes/overlapping-exit.yaml
  1. - verdict: invalid
     - path: fixtures/specification/exec-outcomes/no-default.yaml
  1. - verdict: invalid
     - path: fixtures/specification/exec-outcomes/builtin-outcomes.yaml
  1. - verdict: invalid
     - path: fixtures/specification/exec-outcomes/parse-typed-as-text.yaml
  1. - verdict: valid
     - path: fixtures/specification/exec-outcomes/precondition-declares-toolfailed.yaml
  1. - verdict: invalid
     - path: fixtures/specification/exec-outcomes/precondition-without-toolfailed.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-TOOL-009 in the set of any of its 2 valid fixtures
- a finding cites R-TOOL-009 in the set of each of its 6 invalid fixtures
- R-TOOL-009 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-TOOL-011 -->
### fixture-sweep-R-TOOL-011

<!-- field: test -->
#### Test

fixture_sweep_r_tool_011

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-TOOL-011
- target: processor
- check: tool_signature
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/tool-approval/valid.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-TOOL-011 in its valid fixture's set
- R-TOOL-011 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-REST-001 -->
### fixture-sweep-R-REST-001

<!-- field: test -->
#### Test

fixture_sweep_r_rest_001

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-REST-001
- target: specification
- check: rest_client
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/rest-client/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/rest-client/no-version.yaml
  1. - verdict: invalid
     - path: fixtures/specification/rest-client/undefined-limits.yaml
  1. - verdict: invalid
     - path: fixtures/specification/rest-client/undeclared-path-param.yaml
  1. - verdict: invalid
     - path: fixtures/specification/rest-client/unknown-resource-verb.yaml
  1. - verdict: invalid
     - path: fixtures/specification/rest-client/mutation-without-side-effects.yaml
  1. - verdict: invalid
     - path: fixtures/specification/rest-client/irreversible-without-confirmation.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-REST-001 in its valid fixture's set
- a finding cites R-REST-001 in the set of each of its 6 invalid fixtures
- R-REST-001 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-REST-002 -->
### fixture-sweep-R-REST-002

<!-- field: test -->
#### Test

fixture_sweep_r_rest_002

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-REST-002
- target: specification
- check: rest_server
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/rest-server/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/rest-server/no-binding.yaml
  1. - verdict: invalid
     - path: fixtures/specification/rest-server/public-address.yaml
  1. - verdict: invalid
     - path: fixtures/specification/rest-server/shadowed-endpoint.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-REST-002 in its valid fixture's set
- a finding cites R-REST-002 in the set of each of its 3 invalid fixtures
- R-REST-002 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MODEL-007 -->
### fixture-sweep-R-MODEL-007

<!-- field: test -->
#### Test

fixture_sweep_r_model_007

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MODEL-007
- target: specification
- check: model_dialect
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/model-dialect/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/model-dialect/no-provider.yaml
  1. - verdict: invalid
     - path: fixtures/specification/model-dialect/relative-path.yaml
  1. - verdict: invalid
     - path: fixtures/specification/model-dialect/not-post.yaml
  1. - verdict: invalid
     - path: fixtures/specification/model-dialect/bad-unit.yaml
  1. - verdict: invalid
     - path: fixtures/specification/model-dialect/unknown-field.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MODEL-007 in its valid fixture's set
- a finding cites R-MODEL-007 in the set of each of its 5 invalid fixtures
- R-MODEL-007 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MODEL-002 -->
### fixture-sweep-R-MODEL-002

<!-- field: test -->
#### Test

fixture_sweep_r_model_002

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MODEL-002
- target: specification
- check: expansion_names_fragment
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/expansion-fragment/named.yaml
  1. - verdict: invalid
     - path: fixtures/specification/expansion-fragment/unnamed.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MODEL-002 in its valid fixture's set
- a finding cites R-MODEL-002 in its invalid fixture's set
- R-MODEL-002 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MODEL-004 -->
### fixture-sweep-R-MODEL-004

<!-- field: test -->
#### Test

fixture_sweep_r_model_004

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MODEL-004
- target: specification
- check: compose_entry_shape
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/compose-entry/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/compose-entry/missing-template.yaml
  1. - verdict: invalid
     - path: fixtures/specification/compose-entry/enter-without-on.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MODEL-004 in its valid fixture's set
- a finding cites R-MODEL-004 in the set of each of its 2 invalid fixtures
- R-MODEL-004 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-R-MODEL-005 -->
### fixture-sweep-R-MODEL-005

<!-- field: test -->
#### Test

fixture_sweep_r_model_005

<!-- field: inputs | form: "tree" -->
#### Inputs

- statement: R-MODEL-005
- target: processor
- check: compose_param_binding
- fixtures:
  1. - verdict: valid
     - path: fixtures/specification/compose-binding/valid.yaml
  1. - verdict: invalid
     - path: fixtures/specification/compose-binding/unbound.yaml
  1. - verdict: invalid
     - path: fixtures/specification/compose-binding/captured.yaml

<!-- field: expected -->
#### Expected

- no finding cites R-MODEL-005 in its valid fixture's set
- a finding cites R-MODEL-005 in the set of each of its 2 invalid fixtures
- R-MODEL-005 passes, and the results file records it as pass

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

<!-- case: fixture-sweep-summary -->
### fixture-sweep-summary

<!-- field: test -->
#### Test

fixture_sweep_summary

<!-- field: inputs | form: "tree" -->
#### Inputs

- fixture_set: every fixture of the statement cases above, read from the vendored v2.0/language.yaml
- statements: 51
- fixtures: 203
- valid_fixtures: 60

<!-- field: expected -->
#### Expected

- the fixture set holds 203 fixtures, 60 of them valid
- the fixtures name 51 statements, and each is swept by its own case's test function
- no fixture fails the sweep and none is pending, and the harness prints the passed, failed, and pending counts by statement group

<!-- field: traces -->
#### Traces

- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.1](../software-requirements/srd018-the-verdict.md#r61)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [R6.2](../software-requirements/srd018-the-verdict.md#r62)
- [srd018-the-verdict](../software-requirements/srd018-the-verdict.md) [AC6](../software-requirements/srd018-the-verdict.md#ac6)

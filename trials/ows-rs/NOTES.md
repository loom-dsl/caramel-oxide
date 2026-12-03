# What ows-rs was found to do

Each story of the trial names facts that were read in a source and not run. This file says what each was found to be when it was run, with the test or the script that shows it. `ows-rs` is at 3e62718bb250fe4b34f944f6337f385daf74bc5c throughout, unchanged.

## st009: the runner on one host (2026-12-02)

`ows-rs` builds and runs. With `http` and `sqlite` its closure is 255 packages, and not the 513 of its own lock file, which holds its other crates and their tests too. The trial's lock file started as that one, and every package in it is at the version `ows-rs` was published with. It builds without the network once fetched. Its build scripts compile C: SQLite, and `ring` for TLS.

| As read | As run | Shown by |
| --- | --- | --- |
| A checkpoint falls after each task of the top level and nowhere else. | Held. A run stopped in a nested `do` repeats the inner task that had finished. | `facts::a_checkpoint_falls_only_after_a_task_of_the_top_level`, `one_host::a_run_killed_inside_a_task_repeats_that_task_and_no_other` |
| `Runtime::execute` answers another id than the one the store records. | Held. `$workflow.id` is the store's id too. The trial learns it through a wrapper around the store that announces each new record. | `facts::the_handle_and_the_record_have_different_ids` |
| A resumed run has no `$workflow.input`. | Held: it is null. The run's context is restored, and it is the input until a task exports another, so a document that reads `$context` can be resumed and one that reads `$workflow.input` cannot. | `facts::a_cancelled_run_stays_recorded_as_running_and_resumes_without_its_input` |
| A resumed run has no workflow timeout. | Held for the run as a whole. Each task without a timeout of its own takes the workflow's, in a resumed run too, so a resumed run of n tasks may take n times the limit. | `facts::a_late_run_stays_recorded_as_running_and_resumes_without_its_timeout` |
| A failed write of a checkpoint is a log line, and the run goes on. | Held. The trial's command prints the log's warnings on standard error. | `facts::a_run_goes_on_when_its_checkpoints_are_not_written` |
| A run that its timeout ended, or that was cancelled, can stay recorded as running. | Held for a cancelled run, and for a limit that falls in a later task than the first. In the first task the limit of the task and the limit of the run fall together, and the run was seen recorded as faulted. The trial's runner writes the end itself when it finds a run that ended recorded as running. | the two tests above, and `one_host::a_run_its_own_timeout_ended_is_not_resumed` |
| The HTTP call is refused until the policy allows the network, the scheme, and the host. | Held for each of the three. With the network allowed, an empty list of schemes or hosts allows all of them. | `facts::http_is_refused_until_the_policy_allows_network_scheme_and_host` |

Found beside them:

- The store keeps no output of a finished run, neither in its record nor in its events. A service that answers for a finished instance has to keep the output itself (`facts::a_finished_run_keeps_no_output_in_the_store`).
- A `Runtime` that is dropped is never freed, since its built-in functions hold it and it holds them. The trial keeps one runtime for all its runs (`facts::a_dropped_runtime_is_never_freed`).
- A runtime adds the name of each task it runs to a list that only `take_task_order` empties. A runner that stays up has to empty it (`facts::the_log_of_task_names_grows_until_it_is_taken`).
- The `with` of a registered function has its expressions evaluated one level deep. A nested value has to be given as one expression that builds it (`facts::the_arguments_of_a_function_are_evaluated_one_level_deep`).
- A `WorkflowError` prints without its detail, so a caller that wants to know why reads `problem.detail`.

## st010: the agent step (2026-12-02)

**A registered function can hold the wait.** One step waited 300.17 seconds inside the function `agent` and then took its reply, and the workflow went on to its end. Five other instances of the document started, waited, and ended in the same runtime meanwhile (`agent_step::a_wait_of_five_minutes_holds`, which `trial.sh long-wait` runs). The trial goes on.

| As read | As run | Shown by |
| --- | --- | --- |
| `ows-rs` sets a registered function no limit of its own, and the policy's two time limits are never read. | Held. A function ran 300 ms under limits of 10 ms for a task and for a run. | `facts::the_policys_time_limits_are_not_applied_and_a_function_is_not_told_its_task` |
| The task's timeout ends the wait. | Held. The function is dropped where it waits, so its wait closes, and the document's `catch` receives status 408. | `agent_step::a_step_with_no_reply_ends_in_a_timeout_its_catch_receives` |
| A function is told the workflow's id and the task's definition, and not the task's name or reference. | Held. It is told `{"call": "slow"}` for a task of that call. The document has to name the step. | `facts::the_policys_time_limits_are_not_applied_and_a_function_is_not_told_its_task` |
| The arguments are evaluated one level deep. | Held, so the step's `input` is one expression. | `facts::the_arguments_of_a_function_are_evaluated_one_level_deep` |

What the runner does, on one host with a stub intake that answers as the operator's was read to:

- **An item sent twice.** A run killed during the wait and started again sends the same item, with the same id, a second time. The first reply for the id is the step's, whichever run of the agent it is from.
- **A second reply.** The runner answers it 202, logs it, and changes nothing. After a restart the runner knows no earlier reply, so the rule holds within one life of the runner only, and a reply that came while it was down is lost unless the agent sends it again.
- **A reply that comes first.** One that comes before the post's answer, or before any step asks, is the step's.
- **A step that asks for its id again** is given the reply it had and sends nothing. In a loop that would be the first turn's answer again, since every turn has the step's one name. Two steps of one name that wait at once are refused.
- **An item that is not taken** ends the step in a communication error with the intake's status, and the answer's text in its detail.

What the operator and the agent do with an item sent twice, and with a reply the runner refuses or misses, is for st012's runs on the cluster.

`ows-rs` raises its standard errors under the addresses of DSL 1.1.0, such as `https://open-workflow-specification.org/spec/1.0.0/errors/timeout`, for a document of 1.0.3 too. The dsl-reference of 1.0.3 has `https://serverlessworkflow.io/spec/1.0.0/errors/timeout`. A `catch` that selects by type and is written to 1.0.3 does not match, so the trial's documents select by status.

## st011: an agent's lifecycle (2026-12-02)

**A document alone creates, awaits, and deletes an agent**, with the language's HTTP call to the Kubernetes API and no function of the program's. On kind, beside air-apparent's operator at 7b66333cb, the runner's pod created one Agent, saw it Ready for generation 1, and deleted it, once at the end of its work and once after a catch. The operator had made a Service and a ConfigMap for it, and both were gone (`kind.sh lifecycle`, against Kubernetes 1.36.1). The runner's service account may create, read, and delete Agents in its namespace, and the script asks the API that it may do nothing else it tried.

| As read | As run | Shown by |
| --- | --- | --- |
| The HTTP client trusts the authorities compiled into it and takes no other. The trial crate can have cargo build that client with the host's authorities too. | Held, and it is enough. The crate names reqwest's feature `rustls-tls-native-roots`, cargo builds one reqwest for the program, and `SSL_CERT_FILE` in the pod names the service account's `ca.crt`. `ows-rs` is unchanged and no proxy is needed. Without the variable, or with another authority, no request is made. | `lifecycle::the_apis_certificate_is_checked_and_the_token_is_asked_for`, `kind.sh lifecycle` |
| The token is read once, when a run starts. | Held, and again when a run is resumed. The cluster asks for the token to be replaced after an hour and accepts it for a year, which is the API server's default and can be turned off. So a run of more than an hour goes on here, and on a cluster with the default off it would not. | `lifecycle::an_agent_is_created_awaited_used_and_deleted`, and the claims of a token kind gave a pod |
| A retry needs a count, and a limit of time is never read. | Held. Also, a retry whose count is spent ends the task well, with the task's input as its output, unless the `catch` has a `do` that raises. The trial's document raises there. | `facts::a_retry_whose_count_is_spent_ends_well_unless_the_catch_raises` |
| A task agent is Ready once the operator can take items for it, before any pod of it exists. | Held. Its Ready condition has the reason `IntakeServing`, and it had no pod, Job, or Deployment in either run. | `kind.sh lifecycle` |
| A repeated create answers 409 and a repeated delete 404, each an error with that status. | Held. Each has a `catch` of its own, with no `do`, and the run goes on. | `lifecycle::a_resumed_run_passes_over_a_repeated_create_and_a_repeated_delete` |

Found beside them:

- **The expressions are a part of jq, and one is wrong.** `ows-rs` has an expression engine of its own, about 2,500 lines, with no `as`, `?`, slice, `reduce`, `any`, `sort`, `to_entries`, `tojson`, regular expression, or assignment. DSL 1.0.3 names jq 1.6 or later. Most documents can be written around it: the trial's uses `//` for `?` and `$input` for `as`. A document it cannot take is refused when it is loaded or when it runs, with one exception found: `..` is taken as `.`, so `[..] | length` is 1 for a value jq counts 5 in (`facts::the_expressions_are_a_part_of_jq`).
- **`output: response` puts the bearer token into the workflow's data.** The response it gives holds the request's headers, so a checkpoint writes the token to the store. The trial's documents use the content only (`facts::the_whole_response_of_an_http_call_holds_its_bearer_token`).
- **A `catch` costs its checkpoints.** One `try` around several steps is one task of the top level, so a resumed run repeats all of them. That is why the create has to count a 409 as done.
- **The same task twice is written twice.** The document reads and deletes the Agent by the same long address, written out in each task. An authentication the document names under `use.authentications` is ignored, and the call is sent without it, so the token is written in each task too (`facts::an_authentication_the_document_names_is_not_used`).

## st012: two agents on kind (2026-12-02)

**The runner is a service on the cluster, deployed as an Agent, and one document moves a request through two agents.** On kind, beside air-apparent's operator at 7b66333cb, a pod sent the runner a request and read the instance until it ended. In the passing run the drafter's text reached the printer and the printer's output was the instance's. In the failing run the printer jammed on the text, and the document withdrew the draft. Each took about five seconds, two of them the printer's work (`kind.sh runs passing failing`).

| As read | As run | Shown by |
| --- | --- | --- |
| An agent's reply has an address only when an Agent of the peer's root listens on the channel, so the runner has to be an Agent. | Held. With the runner as an Agent in service mode, both agents name the peer `workflow-runner` and their replies came. An agent whose peer is no Agent is `Degraded` for `UnresolvedBinding` and `Ready` all the same, so a document that waits for `Ready` alone, as the trial's does, would send it an item and never hear of it. | `kind.sh runs`, `kind.sh runs limits` |
| The operator starts an Agent's image with agent-kernel's flags and no command, probes the health path, and asks for a package. | Held. The runner's image has `ows-trial serve` as its entry point, takes the flags, and serves the path. Its profile is its workflow document, in a package of its own. | `service::an_instance_is_started_and_read_by_its_id`, `kind.sh runs` |
| An Agent may name a service account, variables, and a claim. | Held, and it is all the runner needs. What the operator has no flag for, the store, the hosts, and the secrets, comes from variables. | `kind/runner.yaml` |
| The operator makes one Service for a channel, and one port serves callers and agents. | Held. Both use `workflow-runner-replies:8080`. A caller's address carries the name of the agents' channel, which says nothing to a caller. | `kind.sh runs` |
| `ows-rs` keeps no output, and its handle has another id. | The service keeps each output as an event of its own in the same store, and answers under the store's id. A runner that dies between the last checkpoint and that event leaves an instance that is completed and has no output. | `service::a_service_started_again_resumes_the_unfinished_and_answers_for_the_finished` |
| Several runs are in flight, and which is which has to be found. | Held. Two instances waited for the printer at once and each took its own reply, whichever came first. | `kind.sh runs concurrent` |
| A deleted pod's replacement starts while the old pod is ending, so two runners can hold one store. | They would, and the runner does not let them: it locks a file beside the store, and the second waits. It had the store within half a second, since the runner ends as soon as it is asked to. | `service::one_service_at_a_time_has_the_store`, `kind.sh runs deleted` |
| An agent's listener refuses an item from a root its manifest does not name, and the intake takes it all the same. | Held. The intake answered 202, the agent's listener 403, three attempts of the Job failed, and the sender was told nothing. | `kind.sh runs limits` |
| Two Agents of one root cannot both listen on a channel in a namespace. | Held. The second one is `Degraded`: the Service exists and is not its own. So two instances that each create the two agents need a namespace each, or roots of their own, and the peer an agent replies to is found in its own namespace only. | `kind.sh runs limits` |
| The operator's commands build agent-kernel from the checkout, and the cluster pulls nothing that needs a login. | Held. The trial's images go to the same registry on this host. | `kind.sh up` |

Found beside them:

- **The operator takes one package of kind `agent` for an Agent and no more.** The runner's package holds the document and a copy of the manifest its agents share. The runner reads nothing of the manifest, but an Agent with a binding has to name one.
- **An agent that fails says nothing to the workflow.** In a first run the drafter's machine had a fault and no reply was sent. The operator ran the Job three times, gave up, and put `JobsExhausted` on the Agent for a minute, and the step waited. The step's own timeout is the only thing that ends such a wait, so every agent step needs one, and it has to be longer than the agent's retries. A runner that watched the Agent or the Job could know sooner, and would need more rights than the trial's has.
- **A step ends before its agent's Job does.** The reply is the last thing the agent does, and the Job is complete some tenths of a second later. A document that deletes its agents after the last reply deletes a Job that is still active. Nothing is lost here, as the reply is there, but the operator never counts that Job as done.
- **The undo has to be a task of the top level.** Each step, and the undo, is a task of its own with its own `try`, whose `catch` turns the failure into data for the `switch` after it. A run that is stopped during the print repeats the print and nothing before it (`two_agents::a_service_killed_during_the_print_repeats_the_print_and_nothing_before_it`). The natural form, one `try` around the two steps with the undo in its `catch`, would draft and print again whenever the runner is replaced in the middle of it.
- **The document is long for what it says.** It is 222 lines. Creating, awaiting, and deleting the two Agents takes more of them than the two steps, the undo, and the switches between them.
- **A reply names the agent's root** in its `Loom-Root` header, as an item names the runner's. The trial's runner says in its log which root each reply named and takes it from any.
- **What the agents need of Loom 2.0 was enough.** The manifest names the runner as a planned service that emits the agents' request channels and consumes their replies, with a budget, since the two close a cycle. agent-kernel checks both agents against it. A channel's schema cannot say "any JSON value", so an agent's output is an object. The reply is a channel item as any other, and the machine sends it again until it is taken.

**When the runner's pod is deleted during the second step**, the workflow comes to its end and an agent works twice (`kind.sh runs deleted`, with a print of 20 seconds):

1. The new runner resumed the instance within half a second of the old one's end, at the print. It did not draft again.
2. It sent the print's item again, with the same id. The intake keeps no track of ids, so the operator made a second Job, and the printer's tool ran a second time while the first was still at work. The drafter had one Job and the printer two.
3. The first Job finished its print and sent its reply to the new runner, which took it for the step. The work of an agent is not lost with the runner.
4. The instance ended and deleted its agents, and with them the second Job, in the middle of its print. agent-kernel recorded that run as cancelled. A tool that is not safe to stop halfway is stopped halfway.

When the agents stay, the second reply comes too, and the runner answers it 202 and changes nothing (`kind.sh runs missed`). In that run the first print was over within a second, while the runners changed places. The agent's post got no answer for 30 seconds, most likely because it went to the pod that had just gone, and then the agent sent it again and the runner took it. Had the step waited for that reply alone, it would have been half a minute late and not lost. It is the agent's machine that sends again. An agent that sends its reply once would lose it.

So a step is done at least once, and its first reply counts. To have it done once, the item's id would have to stop the second Job, in the intake or in the agent. The id is the same each time, so either could.

**The operator cannot update the runner.** It starts the new pod before it ends the old one, and the new one waits for the store (`kind.sh runs limits`). This is mesh-intelligence/air-apparent#1038. Deleting the pod works, as above.

## st013: what the specifications assume (2026-12-03)

srd019 to srd022 were written while the trial ran, and each lists what it assumes of `ows-rs`. `tests/design.rs` has a test for each of those that no story before this one had run.

| As assumed | As run | Shown by |
| --- | --- | --- |
| A runtime for each instance, whose id generator always answers with the instance's id, gives the instance the runner's own id. | One runtime is enough, and it has to be one, since a dropped runtime is never freed. `ows-rs` asks the generator for the handle's id and for the record's before it hands the run back. A generator that gives one id to both makes the handle, the record, and `$workflow.id` agree. Starts then have to be made one at a time. | `design::an_instance_can_have_the_id_the_runner_chose` |
| A timer of the runner's can end a resumed run. | Held. A resumed run has no handle, and dropping the future it runs in ends it where it is. No later task ran. Its record still says `running`, as after a cancel. | `design::a_timer_of_the_runners_ends_a_resumed_run` |
| A resumed run has a new start time. | Held. `$workflow.startedAt` is the time of the resume, and in a run that was not stopped it stays the same. It is a number of seconds, where DSL 1.0.3 has an object with `iso8601` and `epoch`. | `design::a_resumed_run_has_a_new_start_time` |
| An error a registered function raises reaches a `catch` with its type and status. | Held. A `catch` that names status 408 received it, and one that names 500 let it pass. | `design::an_error_the_function_raises_reaches_the_catch_that_names_its_status` |
| A function registered as `http` takes the place of the interpreter's. | Held, and the policy of `ows-rs` does not apply to it. | `design::a_function_of_the_runners_takes_the_place_of_http` |
| The runner can evaluate the expressions nested in a call's arguments. | Held. The function is given the variables and evaluates at any depth. | the same test |
| An interpreter goes on to the next task when no case of a `switch` matches. | Held. | `design::a_switch_in_which_no_case_matches_goes_on_to_the_next_task` |
| Any `dsl` that starts with `1.` is accepted and an unknown field is dropped. | Held. A document of version 1.9.0 with `iff` for `if` ran, and the condition it misspelt did not count. | `design::another_version_and_a_misspelt_field_are_taken` |
| One process holds several instances, with no limit on their number. | 1,000 instances waited for an agent at once, over one SQLite file, and each ended with its own reply. The test has a stub for the intake, and more were not tried. | `design::a_thousand_instances_wait_for_an_agent_at_once` |

Found beside them:

- **jaq can take the place of the expressions.** `ows-rs` takes an expression engine from its embedder. With jaq 3.1.2 behind it, `..`, `?`, `as`, a slice, `reduce`, `any`, and a regular expression give what jq gives, and the one-step document of the trial runs unchanged (`design::jaq_can_take_the_place_of_the_expressions`, `design::a_document_of_the_trials_runs_on_jaq`). It adds 19 packages to the trial's lock file. The test's adapter takes a string that is one expression and not text with an expression inside it.
- **The trial's documents are valid.** All four are valid against the JSON Schema the specification published with 1.0.3, `schema/workflow.yaml` at its tag v1.0.3 (SHA-256 df3326da907e17e743e9d9e888839481d1557abdf91c592e74f27506ff523f0b). This was checked once by hand, with Python's jsonschema 4.26.0, and is no test of the crate.
- **The HTTP client cannot be left out.** `ows-rs` does not compile without its feature `http`, so the client is there even when the runner registers an `http` of its own. With `http` alone, and no store and no JSON Schema, `ows-rs` is 138 packages on this machine. The trial's runner is 198. Each was counted once by hand, with `cargo tree` in the container. The document model comes from a second git repository, the specification's Rust SDK at 12d7c5b2.
- **Newer packages work.** The lock file keeps the versions `ows-rs` was published with. The OSV database had advisories for 11 of them on 2026-12-03. After `cargo update` in a copy of this directory three were left, `libsqlite3-sys`, `chrono`, and `unsafe-libyaml`, and `trial.sh test` passed there. The lock file here is unchanged.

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

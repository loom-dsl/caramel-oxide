# The ows-rs trial

tpm's epic ep003-ows-rs-trial asks whether [ows-rs](https://github.com/dinosath/ows-rs), embedded unchanged, can run the program's workflow documents. This crate is the trial's runner. It is no part of caramel-oxide's engine, and neither uses the other.

**Do not run cargo on this crate on the host.** `ows-rs` and the crates under it are outside code, and their build scripts and procedural macros run wherever they are built. `trial.sh` fetches, builds, and runs them in a container that holds no credential, and `in-container.sh` refuses the command when anything is in the container's environment or mounts that it does not expect. The repository's workspace excludes this directory, so `cargo xtask ci` neither fetches nor builds any of it.

## What to run

```bash
trials/ows-rs/trial.sh test
```

Fetches the crates, checks the formatting and the lints, and runs the tests. Only the fetch has the network, and it runs none of what it fetched. A Docker volume, `ows-trial-cache`, keeps what was fetched and built.

```bash
trials/ows-rs/trial.sh long-wait
```

Holds one agent step open for five minutes inside the registered function and then sends its reply, while other instances run.

```bash
trials/ows-rs/trial.sh verify
```

Shows that the checkout of `ows-rs` is the commit its author published, 3e62718bb250fe4b34f944f6337f385daf74bc5c, with no file changed, and that the container's check finds a planted credential.

`trial.sh cargo ...` runs another cargo command without the network, and `trial.sh lock ...` one that may change `Cargo.lock`.

```bash
AIR_APPARENT=<a checkout of air-apparent at 7b66333cb> trials/ows-rs/kind.sh lifecycle
```

Runs the lifecycle document in a pod on kind, beside the agent operator. `kind.sh up` brings the cluster up through the operator's own commands first, and `kind.sh down` deletes it. It needs Docker, kind, kubectl, jq, Go, and mage. Its evidence is in `trials/ows-rs/evidence`, which git ignores.

```bash
AIR_APPARENT=<a checkout of air-apparent at 7b66333cb> trials/ows-rs/kind.sh runs passing failing concurrent deleted missed limits
```

Each run has a namespace of its own, deploys the runner there as a service, and has pods send it requests. A run can be named alone.

| Run | What happens | What the script asks of it |
| --- | --- | --- |
| `passing` | The drafter's text reaches the printer. | What it printed is the instance's output, each tool ran once, and nothing of the two agents is left. |
| `failing` | The printer jams on the text. | The draft was withdrawn, and nothing of the two agents is left. |
| `concurrent` | Two requests are in flight at once, with agents the script made. | Both waited for the printer before either had its reply, and each ended with its own text. |
| `deleted` | The runner's pod is deleted while the printer works. | The instance ends, under the id it had. What the new runner did is in `restart.txt`. |
| `missed` | The same, with a print so short that its reply falls due while the runners change places. | The same. |
| `limits` | An item from a root the manifest does not name, a second Agent of one root, an Agent whose replies have no address, and an update of the runner's Agent. | Nothing. What the operator did is in `limits.txt`. |

The evidence of a run is in `evidence/runs/<run>`: the caller's requests and answers, `timeline.txt` with what the runner and the agents said in the order of the node's clock, each pod's log, the Agents and the Jobs as they changed, and `tools.log` with a line for each time a tool ran.

## The service

```
ows-trial serve --profile <document> --channel-listen <address> --store <file> [--root <name>] [--allow-host <host>]... [--secret <name>=<file>]...
```

It runs instances of one document, as many at once as it is asked for, until it is told to end. The flags are the ones the agent operator passes, and it takes and ignores the others the operator passes, so an Agent in service mode runs it with the document as its profile. Where the operator has no flag for something, a variable gives it: `OWS_TRIAL_STORE`, `OWS_TRIAL_ALLOW_HOSTS`, and `OWS_TRIAL_SECRETS`, the last two with commas between the values. `kind/runner.yaml` is the Agent.

| Request | Answer |
| --- | --- |
| `POST /instances`, with the instance's input | 202 and `{"id": ...}` once the store holds the instance, or 400 when the document refuses the input |
| `GET /instances/<id>` | `{"id": ..., "phase": ...}`, with `next`, the index of the top-level task it is at, while the phase is `running`, `output` when it is `completed`, and `error` when it is `faulted`; 404 for an id it does not know |
| `POST /channels/<channel>`, with an agent's reply | 202, or 400 when it is no reply |
| `GET /api/lifecycle/health` | 200 |

When it starts it resumes each unfinished instance of the document in its store, and it answers for the finished ones too. One service at a time has a store: a second one waits until the first has ended, which is how a pod and its replacement share a volume.

## The command

```
ows-trial run <document> --input <file> --store <file> [--allow-host <host>]... [--secret <name>=<file>]... [--listen <address>]
```

It runs a workflow document of DSL 1.0.3 to its end and prints the workflow's output as JSON. If the store, a SQLite file, holds an unfinished run of the document, it resumes that run with the input it was started with and starts no other. A document may call only the hosts the command allows. A secret it names under `use.secrets` is read from its file when the run starts and when it is resumed.

To call an HTTPS server whose certificate a private authority signed, such as the Kubernetes API, set `SSL_CERT_FILE` to that authority's certificate.

With `--listen` the command takes the replies of agents on that address, at `POST /channels/<channel>`, and a document may call the function `agent`:

```yaml
- draft:
    call: agent
    with:
      intake: http://drafter-requests.trial.svc:8080  # the address the agent's channel is at
      channel: requests
      step: draft                                     # a name no other step of the document has
      input: '${ {topic: .topic} }'                   # one expression: ows-rs evaluates one level deep
```

The function posts `{"id": ..., "input": ...}` to the channel and waits for a reply of `{"id": ..., "state": ..., "output": ...}` with the same id. The id is the instance's id, `#`, and the step's name. The step's result is the state and the output. The first reply for an id is the step's, whether it comes before or after the step asks, and a later one is logged and changes nothing.

It leaves with 0 when the workflow completed, with 1 and the workflow's error as JSON on standard error when it failed, and with 2 when the run could not start.

## What is here

- `documents/`: the workflow documents. `two-agents.yaml` is the one of the runs on kind.
- `agents/`: the drafter and the printer, two Loom 2.0 agents, and the application manifest they and the runner share.
- `src/agent.rs`: the registered function `agent`.
- `src/replies.rs`: the endpoint agents reply to, and the steps that wait.
- `src/runner.rs`: the runtime, its store, and the start and resume of a run.
- `src/service.rs`: the instances of one document, over HTTP.
- `src/secrets.rs`: the secrets a document names, read from files.
- `src/store.rs`: the SQLite store of `ows-rs`, with the id of each new run announced.
- `tests/one_host.rs`: the command over documents on one host.
- `tests/agent_step.rs`: the function `agent` against a stub intake.
- `tests/lifecycle.rs`: the lifecycle document against a stub of the Kubernetes API.
- `tests/service.rs`: the service in a process of its own.
- `tests/two_agents.rs`: the document of the runs on kind, against stubs of the API and the intake.
- `tests/facts.rs`: `ows-rs` itself, one test for each fact the trial read in its source.
- `tests/design.rs`: `ows-rs` again, one test for each thing the runner's specifications assume of it and no other test shows. `tests/support/jaq.rs` is jaq as its expression engine.
- `kind/`: what `kind.sh` applies to the cluster.
- `Containerfile.runner` and `Containerfile.package`: the runner's images, and a package of files as the operator mounts one.
- `NOTES.md`: what each fact was found to be when run. The report over all of it is docs/engineering/eng03-the-ows-rs-trial.md.

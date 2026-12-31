<!-- managed:begin: the init and onboard profiles write the text down to managed:end and refresh it on a rerun; write your own notes outside it -->
# Agent instructions

This is a program's subsystem repository, run with agent-kernel and the AI-native
scrum process's profiles, vendored in .sdlc-workflows. Read README.md first:
it says what the repository holds, how the planning hierarchy nests, and
which skill serves each step of the process.

## Rules

- Every change starts as an issue: file it with the specify skill, take it with the pop or implement skill, and deliver it with the merge skill. Never commit to main directly.
- When asked to take or implement an issue without a specified runner, ask whether to delegate to the configured external CLI coding agent (`.sdlc-workflows.yaml` `coding_agent`) or use a native subagent, invoke `implement` (`pop -> Work -> push -> merge`), and after merge audit the merged changes against the issue description, requirements, and specifications, proposing a follow-up issue if gaps remain.
- A change under docs/ is a change of intent: the corpus gate must pass before it merges.
- Run a workflow through its skill: each runs agent-kernel over its profile in .sdlc-workflows, and the profile's words fetch the facts and write the tracker. Never read or edit tracker files by hand. The words do the workflow, and the model writes only language.
- Every planning document and SRD is Markdown with marker tags, in the format of the release docs/external-pins.yaml pins, and reads back within its schema in .sdlc-workflows/schemas, with the fields the design guide the release ships lists for it. Only the tracking database is YAML, each file passing its schema: control/, status/, docs/road-map.yaml, and the issues records under status/issues. After taking a new release, run the upgrade profile to vendor it, add missing files, repair the format, and refresh the skills; the check skill reports what drifted.
- Every figure is Mermaid in a fenced code block inside the Markdown document that shows it. Put no generated image file, and no other diagram source, under docs/.
- Keep and add the semantic navigation tags the guide `semantic-navigation` (the backlog-guide profile prints it) states: `BOOK`, `INVARIANT`, `DECISION`, `BOUNDARY`, `PERF`, `EXTEND`, `TODO`, and `FIXME`, each on a line of its own and outside a `///`, `//!`, or `/** */` doc comment, citing an `ARCHITECTURE.md` decision, an `eng0X` document, or an issue; never commit a `QUESTION:` tag.

## Skills

Workflow skills live in `.sdlc-workflows/agents/<name>/profile.yaml` and are run from the repository root with `agent-kernel`:

    agent-kernel --profile .sdlc-workflows/agents/<name>/profile.yaml --core-root .sdlc-workflows/agent-core --directory .

Pass parameters as top-level string fields in `--request request.json`. Read a workflow's full steps, request parameters, and terminal states from `.sdlc-workflows/agents/<name>/machine.yaml`.

- **backlog** — Read and check the backlog and architecture status. Use for one step; to write a document, use draft.
- **check** — Check a program repository the way CI does, writing nothing. Use when a CI job or a person asks whether the repository is in order.
- **checkouts** — Clone the program's repositories beside the system checkout, or fast-forward them. Use when they are missing, or before reading the whole program.
- **design** — File a design decision as one issue changing only the architecture documents. Use to add or reshape a component or subsystem, or when planning needs one.
- **draft** — Draft a theme, initiative, epic, feature, story, or engineering document with its owner. Use when asked to write or plan one, or describe how a system is built.
- **ideas** — Add, end, or list the ideas for later of a theme, initiative, or epic.
- **implement** — Work an issue or a story's issues from their worktree to the merge that closes them. Use when asked to work, take, or pop an issue or story, or to merge it.
- **init** — Lay down a program's system repository and its skills. Use once to start a program; rerun to check it or take a new release.
- **issue** — Run one operation on the program's issues or labels. Use for a single step, such as filing or closing an issue, outside the pop-to-merge loop.
- **merge** — Deliver a popped issue by the one merge that closes it, behind its gates. Use when asked to merge or deliver an issue whose work is committed.
- **onboard** — Add a repository to a program, filing its registration and installing its skills. Use once in a joining repository; rerun to check it.
- **peer-read** — Record a reviewer's peer read of a release, which the release gate needs. Use when a reviewer asks to approve a release.
- **people** — Name who is on which scrum and epic and who signs off on each scrum, or list them. Use to change or read who is on a scrum or epic.
- **plan** — Plan the next release in the system repository, or a team's sprint in its own. Use when asked to plan the next release, period, or sprint.
- **plate** — List the decisions waiting on a person, and every theme, initiative, and epic under way, or all by sprint. Use when asked what is open, next, done, or in a sprint.
- **pop** — Claim an issue and open its own branch and worktree. Use when a person asks to take or pop one issue into its own worktree.
- **reconcile** — Sweep the program for drift between the registry, the forge, and each repository's documents. Use when it may have drifted, as when repositories move.
- **release** — Release an artifact at the version its commits call for, through its gate to its tag. Use when asked to release or tag an artifact.
- **reports** — File the week's status and rollup issues and collect or check the reports. Use for one reporting step; to write one, use status-report or status-rollup.
- **roll** — Open an upgrade pull request for the installed sdlc-workflows release in each repository behind it. Use to roll a new release across the program.
- **setup** — Get a fresh clone ready to work in. Use right after cloning, or when asked how to get started.
- **site** — Write the program's site. Use when asked for the program's status, timeline, or requirement history as pages.
- **specify** — Turn one request into one admitted issue in this repository. Use when a person describes work, a bug, or a requirements change to file as an issue.
- **sprint-end** — Work the sprint-end issue, summarizing the period with the owner and releasing on confirmation. Use when the owner takes it or asks to close the period.
- **status-report** — Write and merge a person's weekly status report with them. Use when a person takes their status issue or asks to write their status.
- **status-rollup** — Write and merge a team's or the program's weekly rollup with its lead. Use when a lead takes a rollup issue or asks to roll up the week.
- **tasks** — Break a release into a Sprint Goal per team, or a chosen story into its issues. Use to push agreed initiatives downstream or file a story's issues.
- **thread** — Print where a theme, initiative, or epic stands, save it, or mark it done or on hold. Use to pick one up, such as in024, or to stop.
- **upgrade** — Bring a repository to the sdlc-workflows release installed on this host. Use when asked to upgrade or update it after installing a release.
<!-- managed:end -->

## Clean room

caramel-oxide is built from its specifications alone (docs/VISION.md, specification_sufficiency). A session implementing the engine reads mesh-intelligence/loom-specification and this repository, and nothing else: not declarative-agents' agent-core, not the Go tests the 2.0 statements cite as evidence, not kernel-of-truth. A question the specification does not answer becomes a loom-specification issue, and the stall is recorded in the issue that hit it; reading the Go engine to resolve a specification question defeats the experiment this repository exists to run.

A session that implements ep003-runs-sdlc-manager-words, ep004-tpm-runs-on-caramel-oxide, or ep005-words-with-a-model may read one repository more and run one program more, for that epic's work alone. It may read mesh-intelligence/sprint-weaver, whose declarations the epics run and whose test suite is their gate. It may run `agent-kernel` and read what it prints and the files it writes. The Go engine's source and its tests stay closed to this session too: it opens neither mesh-intelligence/air-apparent nor an older declarative-agents checkout.

What decides a question in that work is, in this order:

1. A Loom 2.0 statement that covers the behaviour decides it, whatever `agent-kernel` does.
2. Where no statement covers it, what `agent-kernel` does when it is run decides it, because sprint-weaver depends on it. The behaviour then goes on the list for loom-specification, and the requirement that states it names the run that showed it.

A session that implements ep008-the-applications-run has what a session of ep005-words-with-a-model has, and three things more (ep008-the-applications-run R1.4). It may read mesh-intelligence/writing-manager, mesh-intelligence/loom-examples, and mesh-intelligence/cohere-demo-private. It may read mesh-intelligence/air-apparent's documents and its YAML outside its tests, among them the standard library under agent-core/tools and the parser profiles. It may run `air-apparent` and read what it prints and the files it writes. It opens no Go file of air-apparent, Go test or other, and no older declarative-agents checkout, and it builds each row of docs/engineering/eng08-the-gap-of-the-applications.md only as that row's verdict says.

What decides a question in that work is, in this order (ep008-the-applications-run R1.3):

1. A Loom 2.0 statement that covers the behaviour.
2. caramel-oxide's SRDs.
3. What `air-apparent` does when it is run. The behaviour then goes on the list for loom-specification, as srd023-the-run R8 has it, and the requirement that states it names the release and the run that showed it.

Where a statement, as it is written, refuses what air-apparent loads for an application, the SRD says how caramel-oxide reads the statement, the owner agrees to the reading, and it goes on the list too (srd023-the-run R12).

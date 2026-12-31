<!-- managed:begin: the init and onboard profiles write the text down to managed:end and refresh it on a rerun; write your own notes outside it -->
# Agent instructions

This is a program's system repository, run with agent-kernel and the AI-native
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
- When control/trackers.yaml names a tracker_branch of this repository, it is a program of one repository: the tracker lives on that branch. Never check it out, merge it, or base a branch on it.
- A chat that coordinates other sessions, with no issue of its own, hands off at the sprint's end or when its subject changes, and only when no session it started is working, no background job of its own is running, and no approval waits to be used. It leaves one comment on the open sprint's issue, with the comment word. The next chat reads this file, that issue and its latest hand-off comment, and asks again for each approval not used. The guide sdlc-playbook, which the backlog-guide profile prints, says what the comment holds.

## Skills

Workflow skills live in `.sdlc-workflows/agents/<name>/profile.yaml` and are run from the repository root with `agent-kernel`:

    agent-kernel --profile .sdlc-workflows/agents/<name>/profile.yaml --core-root .sdlc-workflows/agent-core --directory .

Pass parameters as top-level string fields in `--request request.json`. Read a workflow's full steps, request parameters, and terminal states from `.sdlc-workflows/agents/<name>/machine.yaml`.

{{skills}}
<!-- managed:end -->

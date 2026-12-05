Cloning this repository is the first step. To work in it, install agent-kernel, the engine, from loom-dsl/air-apparent, and the sprint-weaver release this repository runs, from mesh-intelligence/sprint-weaver; then get the program's other repositories and the skills. Both repositories are private, so GitHub's command line (gh) fetches each installer and each release, and its login must read both:

```bash
gh auth login
gh api repos/loom-dsl/air-apparent/contents/install.sh -H "Accept: application/vnd.github.raw" | sh
gh api repos/mesh-intelligence/sprint-weaver/contents/install.sh -H "Accept: application/vnd.github.raw" | sh
agent-kernel --profile .sprint-weaver/agents/setup/profile.yaml --core-root .sprint-weaver/agent-core --directory .
```

In a CI job, or in a run whose HOME is not your own, gh has no login: skip `gh auth login` and set `GH_TOKEN` to a token that reads both repositories. Without it, gh reports a private release as "release not found".

agent-kernel installs in `~/.local/bin` unless `--prefix` names another directory, and that directory must be on your `PATH`; it never replaces an `agent` already there. sprint-weaver's declarations install in `~/.local/share/sprint-weaver`. Either installer takes a release's tag after `sh -s --` to install that release rather than the latest.

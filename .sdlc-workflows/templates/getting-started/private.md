Cloning this repository is the first step. To work in it, install agent-kernel, the engine, from caramel-oxide, and the sdlc-workflows release this repository runs, from mesh-intelligence/sdlc-workflows; then get the program's other repositories and the skills. Both repositories are private, so GitHub's command line (gh) fetches each installer and each release, and its login must read both. The sdlc-workflows release brings sdlc-corpus, the corpus checker its profiles read a Markdown corpus with, so a host needs no other program:

```bash
gh auth login
gh api repos/mesh-intelligence/caramel-oxide/contents/install.sh -H "Accept: application/vnd.github.raw" | sh
gh api repos/mesh-intelligence/sdlc-workflows/contents/install.sh -H "Accept: application/vnd.github.raw" | sh
agent-kernel --profile .sdlc-workflows/agents/setup/profile.yaml --core-root .sdlc-workflows/agent-core --directory .
```

In a CI job, or in a run whose HOME is not your own, gh has no login: skip `gh auth login` and set `GH_TOKEN` to a token that reads both repositories. Without it, gh reports a private release as "release not found".

agent-kernel installs in `~/.local/bin` unless `--prefix` names another directory, and that directory must be on your `PATH`; it never replaces an `agent` already there. sdlc-workflows's declarations install in `~/.local/share/sdlc-workflows`. Either installer takes a release's tag after `sh -s --` to install that release rather than the latest.

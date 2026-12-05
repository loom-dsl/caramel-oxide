Cloning this repository is the first step. To work in it, install agent-kernel, the engine, and sprint-weaver, the release whose profiles this repository vendors in .sprint-weaver. Neither installs from a public repository, so a maintainer of the program gives you access to both; then get the program's other repositories and the skills:

```bash
agent-kernel --profile .sprint-weaver/agents/setup/profile.yaml --core-root .sprint-weaver/agent-core --directory .
```

agent-kernel must be on your `PATH`.

# Sentez Engine

Sentez is a local 3D game editor and runtime written in Rust. Build a scene in Studio,
script it in Luau, play it and return to editing. The engine runs without Roblox accounts,
services or downloads. Compatibility varies by member and workflow.

## Start here

Open [Obby](examples/obby) to explore character movement and physics, or
[Hello World](examples/hello-world) for a smaller scripting example.

```sh
cargo run -p sentez-studio -- examples/obby/game.snplace
cargo run -p sentez-studio -- examples/hello-world/game.snplace --open-script ServerScriptService.Main
```

## Current focus

The next milestone is a complete game loop **inside Studio**. The proposed checkpoint
demo combines a playable obstacle course, progress UI, restart, undo and reopening the project.
Game UI and local asset playback are still incomplete. Standalone distribution is deferred.

| Question | Where to look |
|---|---|
| What are we building? | [Product plan](docs/PLAN.md) |
| What should I work on next? | [Ordered tasks and acceptance tests](docs/ROADMAP.md) |
| What works today? | [Capability review](docs/GAPS.md) |
| How do the crates fit together? | [Architecture](docs/ARCHITECTURE.md) · [Contributor guide](AGENTS.md) |
| Which reference behaviors matter? | [Rustudio review](docs/REFERENCE.md) |

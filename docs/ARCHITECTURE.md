# Architecture

Current work follows the [Studio roadmap](ROADMAP.md). See [capabilities](GAPS.md) for verified scope and remaining checks.

## Crates

```
sentez-types        Vector3, CFrame, Color3, UDim2, EnumValue, InstanceId, Variant        (no deps but glam/serde)
sentez-reflection   ClassDb from the class definitions in src/classes/ (docs/CLASS-SYSTEM.md): members, enums, defaults
sentez-import       glTF 2.0 / OBJ importers -> ImportedModel (nodes, meshes, skins, clips); data/config/engine/import_formats.toml (no deps on the DOM yet)
sentez-dom          DataModel: Instance tree, services, change events (DomEvent), undo History, virtual props
sentez-physics      Rapier world, joints, collision groups and spatial queries
sentez-anim         Animation sampling and blending
sentez-luau         Real Luau VM (mlua): Instance userdata, signals, task scheduler, datatypes, Enum, API registry
sentez-render       Scene extraction, Studio-style camera, picking, CPU and wgpu renderers, egui painter
sentez-project      .snplace format, templates (TOML), text property parser, exe packing (.exe export)
sentez-runtime      Game = DataModel + Luau in Play mode, headless; used by player, CLI, tests
sentez-studio       The editor (egui): session, panels, viewport, script editor, data-driven menus
sentez-player       The executable that ships with a game (reads its embedded place)
sentez-cli          `sentez`: parity, new, run, stats, build — for humans, CI and AI agents
```

Dependency direction is strictly downward (see AGENTS.md rule 3).

## Data flow

```
 classes/*.rs ──► sentez-reflection ──► sentez-dom ◄── sentez-project (.snplace, templates)
                                         │ DomEvent queue
                    ┌────────────────────┼────────────────────┐
                    ▼                    ▼                    ▼
                sentez-luau (signals)    sentez-render (Scene)    sentez-studio panels
```

* **One source of truth**: `DataModel`. Luau, the editor and the renderer all read/write it.
* **Events, not callbacks**: mutations push `DomEvent`s; `sentez-luau` turns them into
  `ChildAdded`, `Changed`, `AncestryChanged`… on `LuauRuntime::step`/`pump` (deferred, like Roblox's
  default signal behaviour).
* **Undo**: `begin_recording` / `end_recording` capture reversible ops (`SetProperty`, `SetParent`);
  the editor wraps edits in `EditorSession::edit`, with drag/typing merging.
* **Play mode**: the editor snapshots the DataModel (`Clone`), runs scripts on the live model and
  restores the snapshot on Stop — Studio's behaviour without a second process.

## Luau member resolution (`sentez-luau/src/instance.rs`)
`inst.Key` → (1) Rust registry `api/*` → (2) Luau methods in `prelude.luau` → (3) reflected member
(property / event / unimplemented function) → (4) child named `Key` → error with Roblox's wording.
Writes go through `DataModel::set_property`, which type-checks against reflection.

## Play and networking

Studio runs a local session. [Play lifecycle](../crates/sentez-studio/src/session/play.rs)
owns the edit snapshot and restores it on Stop. Separate networked clients and dedicated
servers are deferred. Input handling must release capture when focus or the viewport is lost.

## Rendering

`sentez-render::Scene` and `Camera` form the rendering contract.
Studio can attach the [wgpu viewport](../crates/sentez-studio/src/gpu_viewport.rs).
The software path supports headless rendering. The standalone [Player](../crates/sentez-player/src/lib.rs)
extracts its own scene and renders it through the same `GpuRenderer` when eframe supplies a wgpu device.
It updates a persistent egui image binding on resize. GUI elements and the console draw above the scene.
Contexts without a wgpu render state, including headless input tests, use `egui_paint`.
See [renderer](RENDERER.md) and [measurement notes](PERF.md).

## Distribution (deferred)

The CLI appends the place bytes to an existing player executable using
[pack.rs](../crates/sentez-project/src/pack.rs). This does not collect external project files.
The current [plan](PLAN.md) focuses on developing and testing games inside Studio.

## Editor UI (`sentez-studio`)
```
config/    typed loaders for data/**            ui/        palette, fonts, Tabler icons
chrome/    menu bar, top row, ribbon            dock/      egui_dock layout built from layout.toml
panels/    Explorer, Properties, Output         actions/   action state, shortcuts, handlers
snapshot/  egui -> CPU rasterizer -> PNG        cli.rs     sentez-studio flags
gizmo/     Move/Scale/Rotate maths + paint      ui/widgets shared controls (cell, checkbox, drop-down …)
viewport/  camera input, outline, transform tool
```
Menus and the ribbon are drawn from `menus.toml` / `ribbon.toml`; an item is greyed (`disabled = true`) until its
handler exists, and a test fails if an enabled item has no handler. `sentez-studio --screenshot` renders the real UI
through egui without a window or GPU, so a change can be checked by looking at the PNG.

## Module layout of the large files
One `impl` per responsibility; the parent `mod.rs` keeps the type, its fields and the public re-exports. Tests live in `tests.rs` next to `mod.rs`.
| Module | Files |
|--------|-------|
| `sentez-dom/src/datamodel/` | `mod.rs` (struct, ctor, accessors), `journal.rs` (revisions, change journal, events, recording), `metadata.rs`, `hierarchy.rs` (create, parent, destroy), `lookup.rs` (find-first, full name), `properties.rs` (properties, attributes), `tags.rs`, `cloning.rs` |
| `sentez-studio/src/session/` | `mod.rs`, `persistence.rs` (new, open, save), `editing.rs` (edit, undo, redo), `selection.rs`, `play.rs` (Play mode) |
| `sentez-studio/src/tree_ops/` | `mod.rs`, `insert.rs`, `clipboard.rs` (copy, cut, paste), `structure.rs` (group, reparent, rename), `drop_rules.rs` (parenting checks) |
| `sentez-studio/src/script_editor/buffer/` | `mod.rs` (types, ctor), `lines.rs`, `editing.rs`, `cursors.rs` |
| `sentez-physics/src/world/` | `mod.rs`, `parts.rs`, `joint_sync.rs`, `sync.rs`, `stepping.rs`, `queries.rs` |
| `sentez-luau/src/runtime/` | `mod.rs`, `input.rs`, `scripts.rs`, `frame.rs`, `loading.rs` (compile, `run_module`) |
| `sentez-project/src/place/` | `mod.rs` (file types), `serialize.rs`, `write.rs`, `read.rs` |

See AGENTS.md for the same map. Public paths did not change; only the files behind them did.

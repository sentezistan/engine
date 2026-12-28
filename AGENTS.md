# AGENTS.md — how to work on Sentez Engine

Read this first. Before moving code or adding a feature, follow `docs/ORGANIZATION.md` and locate its owner in `docs/CODE-MAP.md`. Architecture: `docs/ARCHITECTURE.md`. Plan: `docs/PLAN.md`.

## Golden rules
1. **No hard-coded Roblox knowledge in Rust.** Classes, properties, enums, defaults come from
   `crates/sentez-reflection/src/classes/` (one definition per class, `docs/CLASS-SYSTEM.md`) through `sentez-reflection`. Colours, menus, icons, templates, script containers,
   insertable objects live in `data/**` (TOML). If you type a class name in Rust, ask whether it
   belongs in a data file.
2. **Reflection says what exists, the registry says what is implemented.** A reflected function with
   no implementation must *fail loudly* (`X.Y is not implemented in Sentez Engine yet`). Never stub silently.
3. **Layering is one-way**: `sentez-types → sentez-reflection → sentez-dom → sentez-physics → sentez-luau / sentez-render → sentez-runtime →
   sentez-studio / sentez-player / sentez-cli`. A lower crate never imports a higher one. `sentez-dom` knows nothing
   about Luau, rendering or egui.
4. **Nothing talks to Roblox.** No Roblox URLs at runtime, no Roblox assets in the repo.
5. **Every change ships with a test.** Prefer a Luau script test in `crates/sentez-luau/tests/`.

## Layout and naming (new code follows this; update `docs/CODE-MAP.md`)
* A class with behaviour keeps its own code in a file named after the class (`snake_case`):
  `ScrollingFrame` → `scrolling_frame.rs`. Code shared by several classes lives in the common superclass file, or a file named after its topic (no `common/` folders).
* Class *definitions* stay in `sentez-reflection/src/classes/<group>/<class_name>.rs`.
* Organize files by responsibility. There is no line limit. Keep closely related code together and avoid empty modules, forwarding-only files and duplicated logic.
* `data/config/studio/` (editor), `data/config/engine/` (simulation, rendering), `data/config/player/` (player-facing).
  `audit_*.toml` stay in `data/config/`.
* Tests take the name of the code they cover (`foo.rs` → `foo/tests.rs`; integration suites are `tests/<area>/main.rs` + one file per topic).

## Execution policy for this workspace

Run builds, tests, benchmarks, audits and screenshot generation only on GitHub Actions hosted runners. Never run them on the user's PC or create a local target directory. All verification commands below are runner instructions. Push to main and check the Actions results.

## Verify
```sh
scripts/check.sh                                   # fmt + check + all tests
cargo run -p sentez-cli -- run examples/hello-world/game.snplace 2   # headless end-to-end
cargo run -p sentez-cli -- parity Instance             # per-class API coverage
scripts/shots.sh                                   # headless editor screenshots -> shots/*.png (look at them)
SENTEZ_SHOTS_DIR=shots cargo test -p sentez-render --features gpu --test gpu_render   # GPU scenes (needs an adapter; lavapipe works)
```

## Recipes
| I want to…                           | Edit                                                                             |
|--------------------------------------|----------------------------------------------------------------------------------|
| Implement a method (`Part:GetMass`)   | `crates/sentez-luau/src/api/<class_name>.rs`: write `fn(&Lua,&InstanceRef,MultiValue)`, add to `register` |
| …that must yield (`WaitForChild`)     | `crates/sentez-luau/src/luau/prelude.luau`, under `methods.<Class>.<Name>`           |
| Add a global (`TweenInfo.new`)        | `crates/sentez-luau/src/globals.rs` or a new `datatypes/*.rs` for userdata types     |
| Add a datatype (`Rect`, `Ray`)        | `sentez-types` struct + `Variant` arm → `sentez-luau/src/datatypes/` + `convert.rs`      |
| Computed property (`Position`↔CFrame) | `crates/sentez-dom/src/virtual_props.rs`                                             |
| Fire a script event from Rust         | `sentez_luau::signals::fire(lua, shared, owner_id, "EventName", args)`               |
| Change the menu bar                   | `data/config/studio/menus.toml` (+ a handler arm in `sentez-studio/src/actions/dispatch.rs`) |
| Change the top row / ribbon buttons   | `data/config/studio/ribbon.toml`; icon tints in `data/theme/icon_colors.toml`           |
| Verify a central script tab | `cargo run -p sentez-studio -- examples/hello-world/game.snplace --open-script ServerScriptService.Main --screenshot shots/ours-script.png`; navigation and snapshots in `dock/documents.rs` |
| Change the default dock layout        | `data/config/studio/layout.toml`                                                         |
| Change an Explorer class icon         | `data/theme/class_icons.toml` (Tabler glyph name + colour)                        |
| Add an editor panel                   | file in `sentez-studio/src/panels/`, field + arm in `panels/mod.rs`, `[[panel]]` in `layout.toml` |
| Add a property editor type            | `sentez-studio/src/panels/properties/editors.rs` (+ `components.rs` for compound values) |
| Change Properties order / categories  | `data/config/studio/properties.toml`                                                    |
| Change gizmo look, sizes, snap defaults | `data/config/studio/gizmo.toml`; logic in `sentez-studio/src/gizmo/`                       |
| Change Insert Object | `data/config/studio/insertables.toml` for tags, categories and defaults. `parenting.rs` checks eligibility, `panels/explorer/insert_popup.rs` ranks suggestions, `tree_ops/drop_rules.rs` checks the tree. Suggestions never restrict placement. |
| Change Explorer order / drag timings | `data/config/studio/explorer.toml` |
| Change script editor metrics, popup glyph colours, marker sizes | `data/config/studio/script_editor.toml` (typed in `sentez-studio/src/config/script_editor.rs`) |
| Change any Studio UI string | `data/config/studio/ui_text.toml` (one section per surface, typed in `config/ui_text.rs`) |
| Script editor completion data the API dump lacks (libraries, globals, signatures) | `data/config/studio/script_types.toml`; editor colours in `data/theme/luau_syntax.toml` |
| Add a 3D import format / limit | `data/config/engine/import_formats.toml` + an importer in `crates/sentez-import/` |
| Change the default character rig table | `data/characters/default/rig.toml` (generated by `tools/gen_rig_toml.py`) |
| Add/reorder a default player-script module | `data/gameplay/<file>.luau`, entry in `data/gameplay/defaults.toml` `modules`, a line in `sentez-dom/src/starters.rs` `SOURCES`; load order is the Luau `require` graph (`docs/CHARACTER.md`), never a Rust list |
| Change player names, keys, camera or spawn constants | `data/config/player/player.toml` (surfaced as `Config.player`); block `StarterCharacter`: `data/characters/primitive/rig.toml` + `sentez-dom/src/block_character.rs` |
| Tune character movement feel (accel, coyote, jump buffer, presets) | `data/characters/default/movement.toml`; consumed by `crates/sentez-luau/src/gameplay/motion.rs` (`advance`) through `engine.feel` |
| Change a material's look / behaviour | `data/materials/materials.toml`; textures: `data/materials/README.md` + `tools/gen_textures.py` |
| Update the offline sky | `data/skies/`, `CREDITS.md`, `docs/RENDERER.md`; run GPU test `panorama_times` with `SENTEZ_REQUIRE_GPU=1` |
| Change placement constraints | `gizmo/part_drag.rs`, `viewport/transform_tool.rs` |
| Change command input, key bindings, editor preferences or new-place flow | Studio `command_bar.rs`, `shortcuts.rs`, `studio_settings.rs`, `template_picker.rs` |
| Change render quality levels / atmosphere | `data/config/engine/render_quality.toml`; shaders in `sentez-render/src/gpu/shaders/` |
| Tune physics, material density/friction, joint class mapping | `data/config/engine/physics.toml`; engine in `crates/sentez-physics/` (world, joints, queries, groups) |
| Add a physics-facing Luau member | `sentez-luau/src/api/world_root.rs`, `physics_service.rs`, `workspace.rs` or `base_part.rs` |
| Fix a default / add a class or property | `crates/sentez-reflection/src/classes/mod.rs` and the matching per-class file, `docs/SCHEMA.md` |
| Add a shared control                  | `sentez-studio/src/ui/widgets/` (never hand-draw controls in a panel)                |
| Add a shortcut without a menu entry   | `data/config/studio/shortcuts.toml`                                                     |
| Add a new-place template              | `data/templates/<name>.toml` + list it in `sentez-project/src/templates.rs`               |
| Change theme / viewport look          | `data/theme/*.toml` (palette and every UI metric live in `studio_dark.toml`)     |
| See what the editor looks like        | `sentez-studio [place] --screenshot out.png [--tool move|scale|rotate|transform] [--pivot local|world|selection] [--tab Model] [--click x,y] [--select Name] [--expand A,B] [--play s]` |
| Add a datatype member name | `crates/sentez-reflection/src/classes/datatypes.rs` |

## Conventions
* No needless comments. When one is needed it is short, professional English and explains *why*.
  Public items get a one-line doc if non-obvious.
* Errors shown to scripts mimic Roblox's wording (users search for those strings).
* **One responsibility per file.** There is no line limit, but a file that starts doing several
  independent jobs is split: one file per service, class and panel. No `utils`/`helpers` dumping grounds.
* Layout, colours, icons and menus are data (`data/**`); Rust only interprets them.
* Single-threaded Luau (`Rc<RefCell>`), like Roblox's script thread. Don't add `Arc<Mutex>` there.

## Local workflow verification

- Use `StudioApp::launch` for native Home; `StudioApp::new` deliberately supplies a fixture for snapshots. Folder format: `docs/PROJECT.md`.
- The Studio asset browser and Content picker share `panels/assets/files.rs`. Embedded inventory is generated by `sentez-render/build.rs`; update `docs/ASSETS.md` and provenance for new files.
- Use `sentez_types::names` for API keys in Rust. `python3 scripts/audit-data.py --check` is the CI gate for hard-coded values in Rust and Luau (per-file ratchet in `data/config/audit_baseline.toml`, exceptions with reasons in `data/config/audit_allow.toml`); never raise the baseline, move the value to `data/**` instead. Generated names come from the pinned API, not from the GPL reference.
- Run `SENTEZ_REQUIRE_GPU=1 cargo test -p sentez-render --features gpu --test gpu_render -- --test-threads=1` and the manual profile in `docs/PERF.md`. Never include generated benchmark or roundtrip image churn in unrelated commits.

## Regression review
- Starter sources live in `data/gameplay`, registered in `sentez-dom/src/starters.rs`. Never auto-run user bootstrap sources in Edit. Check template persistence and live fallback with `cargo test -p sentez-runtime --test character`.
- Use `scripts/shots.sh` for Home, Asset Manager, Model and Play. The `--home` flag exercises launch rather than the test editor session. `--assets` isolates the panel; also run `render_populated_browser` in debug to detect invalid egui nesting.
- Geometry exports consume the renderer's unit meshes. Verify topology and undoable modeling in `actions/geometry.rs` and `actions/model.rs`.

## Viewport regression checklist
- Tune `data/config/engine/camera.toml` for navigation and `data/theme/viewport.toml` for selection. Raw device travel is not a velocity. Keep Play and Edit capture cleanup together, including focus loss and hidden tabs.
- Configure graph history in `data/config/studio/frame_graph.toml`, pacing in `render_quality.toml`. Test both render backends with GlobalShadows on and off. Static panels must not trigger camera draft scale.
- For native X11 measurements build `CARGO_PROFILE_DEV_DEBUG=0 cargo build -p sentez-studio`, then `xvfb-run -a /usr/bin/python3 scripts/window-profile.py` (XTest, Python Xlib, Vulkan). Compare frame and isolated input distributions separately, never as hardware numbers. See `docs/PERF.md`.
- Use `SENTEZ_REQUIRE_GPU=1 SENTEZ_SHOTS_DIR=$PWD/shots cargo test -p sentez-render --features gpu --test gpu_render selection_pair -- --nocapture`. Compare identical views and count pixels, not file bytes. Also check Studio overlay lines separately.

## Split modules (file map)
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

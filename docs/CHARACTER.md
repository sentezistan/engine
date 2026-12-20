# Play lifecycle

rustudio v0.10.4 (`play.rs`, `mech.rs`) allows manual LoadCharacter with automatic loading off, waits five seconds by default after death, and estimates the fallback spawn centre at Y=10. Sentez runs its own embedded `data/gameplay` modules. The local player joins after server script registration; an enabled matching RespawnLocation wins over the first eligible spawn. A delayed reload checks character identity before replacing it.

## Rig

The reference keeps custom StarterCharacter motors and copies starter scripts at two distinct lifetimes. We clone player scripts once per join and character scripts per load. `avatar.luau` defines an original segmented teal and amber block rig with 15 visible parts, invisible root and no remote appearance requests. The default mannequin uses the Animate script; the primitive rig is an alternative.

## Humanoid

`mech.rs` records WalkSpeed 16, JumpHeight 7.2, JumpPower take-off factor 1.06 and estimated step height 1.1. The embedded state machine emits old/new states, honours disabled states and makes Dead terminal per spawn. Direct health changes bypass shields; TakeDamage respects them.

Movement uses kinematic model pivots with anchored rig parts, a filtered Rapier floor ray and swept torso box, not full dynamic joint response. Tests exercise falling, walking, a one-stud step, slope limits, disabling jumps, seating, JumpHeight and MoveTo. Swimming and climbing are explicit states, not automatic terrain or ladder detection.

## Camera

The reference `runtime_ext.rs` projection tests distinguish full viewport and inset screen coordinates. Sentez currently has zero game GUI inset. The spring uses exponential time decay. Scriptable and Fixed preserve the assigned frame; Follow aligns behind its subject and Orbital bounds elevation. The default shoulder camera uses a filtered sphere sweep; the classic path uses a ray. See CAMERA.md.

## Input

Reference input probes enumerate held keys as input objects. Sentez tracks pressed keys, releases on blur and evaluates context bindings by descending priority then newest first. Input records are Luau tables. Studio text focus blocks viewport dispatch. Mouse queries exclude the local character; prompts currently support immediate interaction on a nearby part.

## Controls

The reference starts its player modules at join. Sentez supplies its own low-priority context action from `control_module.luau`: camera-relative WASD, Space to jump and Shift for walking. Supply a `ControlScript`, `PlayerScriptsLoader` or `PlayerModule` in StarterPlayerScripts to replace the built-in mapping.

## Evidence

Like the reference player lifecycle tests, the headless tests advance simulated time rather than sleeping. `cargo test -p sentez-runtime --test character` checks Baseplate launch, W, Space, camera focus, wall collision, lava death and a new character at checkpoint Z=-17. In `examples/obby/game.snplace` walk forward to the gold platform and jump over red to green. `shots/m4-obby.png` is the CPU Studio capture at one second. Separately all nine required GPU render tests passed with Mesa lavapipe (one test thread).

## Studio

Reference property layout filters Hidden, Deprecated, NotBrowsable and read permissions above plugin level. We retain read security from the dump; scriptability alone does not determine panel visibility. The independent raw dump test checks inherited names and types across eleven gameplay classes and explicit Explorer icon coverage. Parent and Source follow Sentez's panel exclusions.

## Inspecting and replacing defaults

Rustudio v0.10.4 default_scripts.rs keeps a place's own character scripts and fills gaps on spawn. Sentez embeds original sources only. New templates persist StarterPlayerScripts/PlayerModule (controls + camera), six service modules, and StarterCharacterScripts/Animate. Animate drives the character's animation tracks (see ANIMATION.md); ModuleScripts placed in StarterCharacterScripts are cloned into the character and can be required by its LocalScripts (they never run on their own, as in Roblox). Edit Source normally. The last same-named child wins. Play fills missing starters in the temporary snapshot and clones them into PlayerScripts or the character. Stop discards that snapshot. Right-click either starter container → Insert Default Player Scripts to persist missing entries without replacing edits. PlayerModule is required once; an optional start function binds input and camera. Service modules receive engine and methods at bootstrap; edit commands never run project bootstrap code.

Spawn clearance uses HipHeight plus half the root height; horizontal facing avoids inheriting a tilted pad's roll. Camera smoothing snaps over teleports longer than the boom. Stop restores pre-play tabs, history, selection and clipboard in addition to the scene.

Server Run uses no local player or render callbacks. Pause releases held client actions and blocks both input and simulation updates. StarterGui and StarterPack templates copy into PlayerGui and Backpack on character load. `tilted_pad_respawns_upright` exercises explicit RespawnLocation and vertical clearance. Interactive movement and mouse feel have not been verified on a physical desktop.

## Rotation regression (build 13)
Rustudio v0.10.4's play_server_character_tests drives a focused, joined player with keyboard transitions at 60 Hz. Here we drive the public input bridge in Baseplate, also varying frame duration. World position and heading must change; local limb offsets, sizes and unit axes must not.

## Feel presets (`data/characters/default/movement.toml`)

Every movement constant of the embedded controller (`data/gameplay/movement.luau`) is data: acceleration and deceleration on ground and in air, facing smoothing, coyote time, jump buffer, step height, fall-speed cap, landing recovery, probe sizes, fixed step. `[base]` lists every key; `[presets.roblox_classic]`, `[presets.tps_shoulder]` (default) and `[presets.platformer]` override what differs. Rate `0` means instant. Select a preset per spawn with the StarterPlayer attribute `CharacterFeelPreset` (name in `preset_attribute`). Rust only converts the TOML into `engine.feel` (`crates/sentez-luau/src/feel.rs`).

The controller steps with an accumulator at `fixed_step`, so the same input for the same total time moves the character the same distance at 30, 60 or 120 Hz.

Measured by `cargo test -p sentez-runtime --test feel` (headless, 60 Hz frames, WalkSpeed 16):

| Quantity | tps_shoulder | roblox_classic |
|---|---:|---:|
| Time to 99% of WalkSpeed | 0.1833 s (16 / 90) | 0.0167 s (one frame) |
| Time to stop after release | 0.1333 s (16 / 120) | 0.0167 s |
| Distance in 1 s at 30 / 60 / 120 Hz | 14.6437 / 14.6437 / 14.6437 studs | - |
| Jump 0.05 s after leaving a ledge (coyote 0.12 s) | jumps | does not |
| Jump pressed 0.025 s before landing (buffer 0.1 s) | jumps on landing | does not |
| Jump pressed 0.5 s before landing | ignored | ignored |

Not done in this pass: the Character Tuning panel and preset save/load, the camera preset file, the mannequin skinned rig, Animator/AnimationTrack and the modular `--!strict` module split (the existing modules are still `avatar`, `camera`, `controls`, `humanoid`, `input`, `movement`, `players`, `animate`).

## Boundary table (build 17, measured by reading the code at 3e76985)

| Behaviour | Where it lives now | Where it belongs | Status |
|---|---|---|---|
| Physics step, floor ray, swept box (`Raycast`, `Blockcast`) | Rust (`sentez-physics`, Rapier) called from Luau | Rust | correct |
| Controller step: velocity, accel/decel, coyote, jump buffer, step/slope, landing | Luau `movement.luau` over `engine.feel` | Luau (feel), with ground/step queries as Rust primitives | correct, no Rust primitive for "ground state" yet; the controller composes two casts per step |
| Humanoid state machine and events | Luau `humanoid.luau` | Rust (fast, identical for everyone) | **mismatch**, not moved yet |
| Input events (key, mouse, blur) | Rust bridge (`runtime.input`) into Luau `input.luau` (ContextActionService, UserInputService) | Rust events, Luau services | correct |
| Control mapping (WASD, jump, walk) | Luau `control_module.luau`, keys from `data/config/player.toml` | Luau | correct, values now data |
| Camera behaviour (orbit, follow, zoom, collision arm) | Luau `control_module.luau` (`module.camera`), constants from `player.toml` | Luau; the collision probe is the Rust `Raycast` | correct |
| Camera projection (`WorldToViewportPoint`, rays) | Luau `camera.luau` | Rust primitive | **mismatch**, not moved yet |
| Viewport size to camera | Studio/player push `engine.view(...)` | Rust | correct |
| Avatar construction | Luau `avatar.luau` from `data/characters/primitive/rig.toml` | Luau, rig from data; mannequin pending (needs skinned render) | rig now data, mannequin not done |
| Animation | none (`animate.luau` only mirrors the state into an attribute) | Rust blender, Luau Animate | **not implemented** |
| Gameplay module order | `require` graph (below); Rust only runs the tiny `ClientBootstrap` (`data/gameplay/bootstrap.luau`) | `require` chain | **done** (build 17) |

Data sources: `data/config/player.toml` (names, keys, input, spawn), `data/config/camera.toml` (camera), `data/characters/default/movement.toml` (movement feel),
`data/characters/primitive/rig.toml` (block rig), all surfaced to the embedded modules as `engine.config.*` / `engine.feel`.

## Module graph (build 17)

`defaults.toml` no longer has a `bootstrap` order list. Rust runs `ClientBootstrap` once outside Edit; it requires the
`Players` module (always) and, on the client (Play), `PlayerModule`, and calls their `install()`. Each `install()` first installs
what it `require`s, so the order is the graph:

```
ClientBootstrap -> Players -> Config, Avatar(Config), Humanoid, Movement(Config, Humanoid), Input(Config)
                -> PlayerModule -> ControlModule(Config), CameraModule(Config)
```

* `PlayerModule:GetControls()` returns `ControlModule` (`Enable`, `Disable`, `GetMoveVector`); `GetCameras()` returns `CameraModule`.
  It hooks controls into player join through `engine.joinHooks`.
* Delete `PlayerModule`: a warning is printed, the character still spawns, WASD does nothing. Delete `Players`: warning, no characters. A broken
  module prints its error; the engine continues. Restore Default Player Scripts restores sources and missing modules.
* A place whose StarterPlayerScripts is missing or empty is filled in on Play/Run (legacy places); otherwise deletions are respected.
* ModuleScripts under StarterPlayerScripts/PlayerScripts get `(engine, methods)` as chunk arguments, so the copy in PlayerScripts shares
  state (`engine.controlState`, `engine.installed`). Edit mode runs none of it.
* Circular `require` raises `Requested module was required recursively` (it used to recurse until the stack overflowed).
* Bugs found while converting: hidden install-order dependencies (`Avatar` used `methods.Player` defined by `Players`; `Input` too),
  a stub `engine.camera`/`engine.view` in `camera.luau` silently overwritten by `control_module.luau`, `move_to_timeout` ignored (literal 8 in code).
* Not done: `--!strict` type annotations (no `luau-analyze` available here), the `Animate` rewrite, `AnimationModule`.

Tests (`crates/sentez-runtime/tests/character.rs`): delete/restore, broken module, `require(PlayerModule):GetControls()` from the
StarterPlayerScripts copy and the PlayerScripts copy, editing `ControlModule` changes movement (walk distance 30 frames > 1 vs < 0.5), every default module required
by another module, no cycles, circular require error.

## Everything drawn is in the Explorer

Scene extraction (`sentez-render/src/scene.rs`) walks `Workspace` descendants only; the skinned mannequin is drawn from the
`HumanoidRootPart` of a character `Model` that is a normal Workspace child (Humanoid, Animator, Bones, parts), so it is listed and
selectable in the Explorer. Edit mode draws no character; Stop restores the snapshot and the character disappears. When Play
creates the character the Explorer expands Workspace and scrolls to it once. Tests: `panels/explorer/tests.rs`
(`every_drawn_part_is_a_dom_instance_in_edit_and_play`, `playing_character_is_in_the_explorer_and_edit_has_none`).

Audit of other state that is drawn or runs without a DOM instance: the viewport grid, the selection outline, the transform gizmo and
(F3) the marquee are Studio overlays, declared in `data/config/explorer.toml` `render_only`. Sky and lighting are read from the `Lighting`/`Sky`
instances; the Play camera is `Workspace.CurrentCamera`; the editor camera is mirrored into `Workspace.Camera`. No other render-only
objects were found.

### Movement bindings (P3)

`data/characters/default/movement.toml` is the single movement profile. `third_person` and `roblox` are aliases for `tps_shoulder` and `roblox_classic`. Speeds scale with Humanoid.WalkSpeed relative to `reference_walk_speed`. Default TPS walk/jog/sprint/crouch: 6/16/20/5 studs per second. `data/config/player.toml` binds walk to LeftShift, sprint to X and crouch to C. Crouch shortens the movement collision probe, not the visual rig. `Aiming` or `Strafing` on the Humanoid aligns yaw with the camera if AutoRotate is on. Otherwise rotation follows displacement with exponential `rotation_rate`. Ground friction is an additional braking acceleration. Disable unbinds the action and clears movement. Physical keyboard feel has not been verified.

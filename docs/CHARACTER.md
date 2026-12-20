# Play lifecycle

rustudio v0.10.4 (`play.rs`, `mech.rs`) allows manual LoadCharacter with automatic loading off, waits five seconds by default after death, and estimates the fallback spawn centre at Y=10. Sentez implements the service in `crates/sentez-luau/src/gameplay/players.rs`. Edit and server Run have no local join. Play joins after server setup; Stop restores the Edit snapshot. Respawn reads `Players.RespawnTime` from the reflected property, not a timer constant in the script. The local player joins after server script registration; an enabled matching RespawnLocation wins over the first eligible spawn. A delayed reload checks character identity before replacing it.

## Rig

The reference keeps custom StarterCharacter motors and copies starter scripts at two distinct lifetimes. We clone player scripts once per join and character scripts per load. `gameplay/avatar.rs` builds an original segmented teal and amber block rig with 15 visible parts, invisible root and no remote appearance requests. The default mannequin uses the Animate script; the primitive rig is an alternative.

## Humanoid

`mech.rs` records WalkSpeed 16, JumpHeight 7.2, JumpPower take-off factor 1.06 and estimated step height 1.1. The native state machine (`gameplay/humanoid.rs`) emits old/new states, honours disabled states and makes Dead terminal per spawn. Direct health changes bypass shields; TakeDamage respects them.

Movement uses kinematic model pivots with anchored rig parts, a filtered Rapier floor ray and upright Rapier capsule sweep, not full dynamic joint response. Tests exercise falling, walking, a one-stud step, slope limits, disabling jumps, seating, JumpHeight and MoveTo. Swimming and climbing are explicit states, not automatic terrain or ladder detection.

## Camera

The reference `runtime_ext.rs` projection tests distinguish full viewport and inset screen coordinates. Sentez currently has zero game GUI inset. The spring uses exponential time decay. Scriptable and Fixed preserve the assigned frame; Follow aligns behind its subject and Orbital bounds elevation. The default shoulder camera uses a filtered sphere sweep; the classic path uses a ray. See CAMERA.md.

## Input

Reference input probes enumerate held keys as input objects. `gameplay/input.rs` tracks pressed keys, releases on blur and evaluates context bindings by descending priority then newest first. Input records are Luau tables. Studio text focus blocks viewport dispatch. Mouse queries exclude the local character; prompts currently support immediate interaction on a nearby part.

## Controls

The reference starts its player modules at join. Sentez supplies its own low-priority context action from `control_module.luau`: camera-relative WASD, Space to jump and Shift for walking. Supply a `ControlScript`, `PlayerScriptsLoader` or `PlayerModule` in StarterPlayerScripts to replace the built-in mapping.

## Evidence

Like the reference player lifecycle tests, the headless tests advance simulated time rather than sleeping. `cargo test -p sentez-runtime --test character` checks Baseplate launch, W, Space, camera focus, wall collision, lava death and a new character at checkpoint Z=-17. In `examples/obby/game.snplace` walk forward to the gold platform and jump over red to green. `shots/m4-obby.png` is the CPU Studio capture at one second. Separately all nine required GPU render tests passed with Mesa lavapipe (one test thread).

## Studio

Reference property layout filters Hidden, Deprecated, NotBrowsable and read permissions above plugin level. We retain read security from the dump; scriptability alone does not determine panel visibility. The independent raw dump test checks inherited names and types across eleven gameplay classes and explicit Explorer icon coverage. Parent and Source follow Sentez's panel exclusions.

## Inspecting and replacing defaults

New templates have five ModuleScripts in StarterPlayerScripts and one LocalScript, Animate, in StarterCharacterScripts. PlayerScripts are cloned once per join. Character scripts are cloned on every spawn; ModuleScripts run only when required. The last same-named child wins. For legacy places with no player scripts, Play/Run populate a temporary snapshot. With a nonempty container, intentional deletions remain effective. Stop discards the snapshot.

Insert Default Player Scripts only fills missing entries in the selected container. Restore on StarterPlayerScripts resets all five sources **and Animate**; restore on StarterCharacterScripts resets Animate alone. Back up any edits first. Old serialized places may still contain retired ModuleScripts; native services never require them. Review legacy custom scripts that used private `engine.record` or `methods` patches; restore current controls if necessary. There is no automatic source rewrite.

Spawn clearance uses HipHeight plus half the root height; horizontal facing avoids inheriting a tilted pad's roll. Camera smoothing snaps over teleports longer than the boom. Stop restores pre-play tabs, history, selection and clipboard in addition to the scene.

Server Run uses no local player or render callbacks. Pause releases held client actions and blocks both input and simulation updates. StarterGui and StarterPack templates copy into PlayerGui and Backpack on character load. `tilted_pad_respawns_upright` exercises explicit RespawnLocation and vertical clearance. Interactive movement and mouse feel have not been verified on a physical desktop.

## Rotation regression (build 13)
Rustudio v0.10.4's play_server_character_tests drives a focused, joined player with keyboard transitions at 60 Hz. Here we drive the public input bridge in Baseplate, also varying frame duration. World position and heading must change; local limb offsets, sizes and unit axes must not.

## Feel presets (`data/characters/default/movement.toml`)

Every movement constant of the embedded controller (`crates/sentez-luau/src/gameplay/motion.rs`) is data: acceleration and deceleration on ground and in air, facing smoothing, coyote time, jump buffer, step height, fall-speed cap, landing recovery, probe sizes, fixed step. `[base]` lists every key; `[presets.roblox_classic]`, `[presets.tps_shoulder]` (default) and `[presets.platformer]` override what differs. Rate `0` means instant. Select a preset per spawn with the StarterPlayer attribute `CharacterFeelPreset` (name in `preset_attribute`). `feel.rs` converts the TOML into `engine.feel` (`crates/sentez-luau/src/feel.rs`).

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

## P5 boundary and call order

`gameplay.rs` installs a per-VM native service registry, separate from the editable Luau methods table. `instance.rs` resolves the built-in API first, then these native services, before Luau fallback. State and input records are isolated per VM. Reflected properties still live on DOM instances.

| Owner | Responsibilities |
|---|---|
| Rust `humanoid.rs`, `motion.rs`, `sentez-physics` | Health clamping, ForceField damage protection, terminal Dead, state enable flags, state and health signals, Move and MoveTo, fixed PreSimulation step, ground ray, capsule sweep, jump and recovery. Crouching lowers the centre by half the height difference to keep the base fixed. |
| Rust `players.rs`, `avatar.rs` | PlayerAdded, join hooks, LoadCharacter/Async, character removal and spawn, shield, script copies, identity-guarded delayed reload, PlayerRemoving. |
| Rust `input.rs` | Key state, mouse ray, action priority, most-recent-first ties and Sink. Callbacks receive a snapshot and can unbind themselves. Blur clears held keys and sends End; Studio key_gate remains upstream. |
| Luau | ClientBootstrap installs CameraProjection in Run/Play and PlayerModule in Play. PlayerModule requires CameraModule and optionally ControlModule. Config exposes data. Animate drives tracks on the spawned character. |

Camera and control choices remain editable. Without PlayerModule the character and Humanoid still work but no default camera or controls attach. Without ControlModule the camera remains. Without Animate the character moves in bind pose. Verify with `cargo test -p sentez-runtime -p sentez-luau`, including `character`, `starters`, `animate`, `camera`, `feel`, `primitive_rig` and `runtime`.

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

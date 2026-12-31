# Play lifecycle

rustudio v0.10.4 (`play.rs`, `mech.rs`) allows manual LoadCharacter with automatic loading off, waits five seconds by default after death, and estimates the fallback spawn centre at Y=10. Sentez implements the service in `crates/sentez-luau/src/gameplay/players.rs`. Edit and server Run have no local join. Play joins after server setup; Stop restores the Edit snapshot. Respawn reads `Players.RespawnTime` from the reflected property, not a timer constant in the script. The local player joins after server script registration; an enabled matching RespawnLocation wins over the first eligible spawn. A delayed reload checks character identity before replacing it.

## Optional character package

In Home, **Include playable character and controls** selects the character separately
from the scene. Empty starts unchecked. Enabling it adds a rig and scripts but no
ground to Empty. Turning it off for Baseplate preserves the floor and lighting and
omits the spawn pad. The checkbox only applies when creating a project.

New opted-in projects store two editable ModuleScripts under
`StarterPlayer.CharacterPackage`. Edit their source before Play. Modules load once
per runtime through the normal module cache. Each spawn gets a new movement
controller and a private scalar copy of its movement preset.

- `MovementRules(feel)` returns a table of synchronous callbacks. `drive` selects
  speed and acceleration. `jump` tracks the jump buffer, ledge grace period and
  landing recovery. `launchSpeed` sets the initial upward speed. `airStep` returns
  the vertical displacement and the next vertical velocity.
- `LifeRules` supplies `protection` (shield duration), `damage` (applied damage),
  `shouldDie` (health threshold), `fellBelowWorld` and `bind` (death subscription
  and delayed reload). A queued reload checks that the player is still local,
  still owns the same character and still has automatic loading enabled.
- Rust synchronizes the fixed step, queries collisions, applies the pivot, clamps
  health and publishes Humanoid state changes. Standalone Humanoids retain their
  native health and damage behavior.

The package registration is saved in place metadata. Old places use bundled
compatibility rules and ignore unrelated folders with the same name. Removing the
registered folder suppresses character loading. Removing just one required module
reports an error. Neither operation removes separately installed player scripts.
See `crates/sentez-runtime/tests/character/character_package.rs`.

## Capsule queries without a character

Sentez exposes the same upright capsule sweep used by the starter controller to Luau.
It needs no player, skeleton or Humanoid. The script owns movement and state.

```luau
local settings = {
    width = 1, height = 2, clearance = 1.2, maxSlopeAngle = 45,
    skin = 0.02, snap = 0.05, stepHeight = 0.2,
}
local origin = Vector3.new(0, 3, 0)
local desired = Vector3.new(2, 0, 0)
local travel, floor = workspace:SweepCapsule(origin, desired, settings)
local target = origin + travel
if floor then
    target = Vector3.new(target.X, floor.Position.Y + settings.clearance, target.Z)
end
```

Pass optional `RaycastParams` as the fourth argument to exclude the moving object.
The origin is the capsule center. Width is the diameter and height includes the end caps.
Clearance measures the center's resting height above support. The slope limit is in degrees
from 0 to 90. Skin, snap, stepHeight and descent are optional nonnegative distances
defaulting to zero. Descent extends the downward probe for a predicted fall.
Travel is horizontal. Support is a center ray hit or nil. The query does not slide along
walls, integrate gravity, test overhead space or apply the result to an object.

## Rig

The reference keeps custom StarterCharacter motors and copies starter scripts at two distinct lifetimes. We clone player scripts once per join and character scripts per load. `gameplay/players/player.rs` builds an original segmented teal and amber block rig with 15 visible parts, invisible root and no remote appearance requests. The default mannequin uses the Animate script; the primitive rig is an alternative.

## Humanoid

`mech.rs` records WalkSpeed 16, JumpHeight 7.2, JumpPower take-off factor 1.06 and estimated step height 1.1. The native state machine (`gameplay/humanoid.rs`) emits old/new states, honours disabled states and makes Dead terminal per spawn. Direct health changes bypass shields; TakeDamage respects them.

A registered movement controller drives the model pivot. Rapier treats unanchored descendants as kinematic while the controller is active and respects explicit Anchored values. The controller uses a filtered floor ray and upright capsule sweep. Tests exercise falling, walking, a one-stud step, slope limits, disabling jumps, seating, JumpHeight and MoveTo. Swimming and climbing are explicit states, not automatic terrain or ladder detection.

## Camera

The reference `runtime_ext.rs` projection tests distinguish full viewport and inset screen coordinates. Studio creates ScreenGuis with IgnoreGuiInset set to false. Shared GUI layout reserves the configured top inset for these screens. Legacy files without the property retain full viewport coordinates. Classic zoom respects player distance limits. LockFirstPerson captures the mouse and temporarily fades character parts. The spring uses exponential time decay. Scriptable and Fixed preserve the assigned frame; Follow aligns behind its subject and Orbital bounds elevation. The default shoulder camera uses a filtered sphere sweep; the classic path uses a ray. See CAMERA.md.

## Input

Reference input probes enumerate held keys as input objects. `gameplay/user_input_service.rs` tracks pressed keys, releases on blur and evaluates context bindings by descending priority then newest first. Input records are Luau tables. Studio text focus blocks viewport dispatch. Mouse queries exclude the local character; prompts currently support immediate interaction on a nearby part.

## Controls

In projects with the updated starter PlayerModule, the game can take over movement
without replacing the character or changing the camera subject.

```luau
local player = game.Players.LocalPlayer
local controls = require(player.PlayerScripts.PlayerModule):GetControls()
local vehicle = workspace.Vehicle
controls:SetTarget(vehicle)
local step = game:GetService("RunService").PreSimulation:Connect(function(dt)
    if controls:GetTarget() ~= vehicle then return end
    local direction = controls:GetMoveVector()
    -- Apply your own steering and collision rules here.
end)
-- On exit, disconnect step and call controls:SetTarget(nil).
```

The vector is normalized input in local axes. Jump is available through
`controls:IsJumpHeld()`. Switching targets clears held input, so a fresh press is
required. Destroying the target returns control to the current character, if present.
The game owns external movement and any connections it creates. Empty projects do
not install PlayerModule automatically.

The reference starts its player modules at join. Sentez supplies its own low-priority context action from `control_module.luau`: camera-relative WASD, Space to jump and Shift for walking. Supply a `ControlScript`, `PlayerScriptsLoader` or `PlayerModule` in StarterPlayerScripts to replace the built-in mapping.

## Evidence

Like the reference player lifecycle tests, the headless tests advance simulated time rather than sleeping. `cargo test -p sentez-runtime --test character` checks Baseplate launch, W, Space, camera focus, wall collision, lava death and a new character at checkpoint Z=-17. In `examples/obby/game.snplace` walk forward to the gold platform and jump over red to green. `shots/m4-obby.png` is the CPU Studio capture at one second. Separately all nine required GPU render tests passed with Mesa lavapipe (one test thread).

## Studio

Reference property layout filters Hidden, Deprecated, NotBrowsable and read permissions above plugin level. We retain read security from the dump; scriptability alone does not determine panel visibility. The independent raw dump test checks inherited names and types across eleven gameplay classes and explicit Explorer icon coverage. Parent and Source follow Sentez's panel exclusions.

## Inspecting and replacing defaults

New templates have four ModuleScripts and a PlayerScriptsLoader LocalScript in StarterPlayerScripts and one LocalScript, Animate, in StarterCharacterScripts. PlayerScripts are cloned once per join. Character scripts are cloned on every spawn; ModuleScripts run only when required. The last same-named child wins. New templates record initialization in place metadata. Empty containers and deleted models stay that way on save, reopen, Play and Stop. The explicit Insert and Restore commands remain available. Unmarked legacy places still use a temporary compatibility snapshot during Play/Run. An empty legacy place cannot distinguish intentional deletion from never having received defaults.

Insert Default Player Scripts only fills missing entries in the selected container. Restore only resets the selected container. It previously overwrote custom Animate sources when restoring unrelated player scripts. Back up any edits first. Old serialized places may still contain retired ModuleScripts; native services never require them. Review legacy custom scripts that used private `engine.record` or `methods` patches; restore current controls if necessary. Saved modules always run as written; no private arguments are passed. An untouched old default (recognized by name, normalized length and CRC32 in `data/gameplay/defaults.toml`) logs a warning that names Restore Default Player Scripts. Camera projection (`WorldToViewportPoint`, `ScreenPointToRay`, …) is engine API in `sentez-luau/src/api/camera.rs`.

PlayerScriptsLoader requires the live PlayerModule once. All ModuleScripts run with zero arguments. Config is ordinary editable Luau generated from the TOML settings at template creation. ControlModule sets Humanoid attributes for walking, sprinting and crouching. The native motion controller reads them alongside WalkSpeed. Animate loads tracks through the character's Animator.

Spawn clearance uses HipHeight plus half the root height; horizontal facing avoids inheriting a tilted pad's roll. Camera smoothing snaps over teleports longer than the boom. Stop restores pre-play tabs, history, selection and clipboard in addition to the scene.

Server Run uses no local player or render callbacks. Pause releases held client actions and blocks both input and simulation updates. `tilted_pad_respawns_upright` exercises explicit RespawnLocation and vertical clearance. Interactive movement and mouse feel have not been verified on a physical desktop.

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
| Rust `players/`, `common/` | PlayerAdded, join hooks, LoadCharacter/Async, character removal and spawn, shield, script copies, identity-guarded delayed reload, PlayerRemoving. |
| Rust `input.rs` | Key state, mouse ray, action priority, most-recent-first ties and Sink. Callbacks receive a snapshot and can unbind themselves. Blur clears held keys and sends End; Studio key_gate remains upstream. |
| Luau | PlayerScriptsLoader starts PlayerModule in Play. PlayerModule requires CameraModule and optionally ControlModule. Config exposes data. Animate drives tracks on the spawned character. |

Camera and control choices remain editable. Without PlayerModule the character and Humanoid still work but no default camera or controls attach. Without ControlModule the camera remains. Without Animate the character moves in bind pose. Verify with `cargo test -p sentez-runtime -p sentez-luau`, including `character`, `starters`, `animate`, `camera`, `feel`, `primitive_rig` and `runtime`.

## Everything drawn is in the Explorer

The character `Model` is a normal Workspace child. Its tree, as built by `mannequin` (`sentez-dom/src/character.rs`):

```
Model            PrimaryPart = HumanoidRootPart
|- HumanoidRootPart  Part      SentezRole=Collider  Size = player.toml root_size, Transparency 1
|- Humanoid          > Animator
`- Mannequin         MeshPart  SentezRole=Visual    MeshId = rig.toml source, HasSkinnedMesh, Size = visual_size, Color tint
   `- root (Bone) > pelvis > ... (65 Bones, RetargetPart attribute)
```

The drawn mannequin is the `Mannequin` MeshPart, nothing else. Everything that is rendered comes from its properties:
`Size` is the visual scale (per axis, against the bind-pose extent), `Color` multiplies the vertex colours, `Transparency`
and `LocalTransparencyModifier` (the camera fade, read from the mesh or the model's PrimaryPart) set the opacity, `CFrame`
places it, and the Bones below it supply the pose through `Transform`. Which mesh a Bone drives is the tree: a Bone drives its
ancestor MeshPart. `Transparency = 1` hides it (BasePart has no `Visible` property), deleting it removes the draw, and the
next frame reflects any property change. `Material` and `TextureID` are ordinary BasePart properties that the skinned
pipeline does not read yet.

Visual and physics are separate objects (A29). `HumanoidRootPart` is the collider box and `Humanoid` movement uses the
capsule from `movement.toml`; `Mannequin` has `CanCollide`, `CanQuery` and `CanTouch` off. Resizing the root changes only
physics, resizing the mesh only the picture. `visual_size` in `player.toml` must equal the asset's bind extent at `height`
(checked by `visual_size_in_data_matches_the_asset`); `facing_degrees` must be a multiple of 180 because the per-axis scale
is applied in asset axes. The skinned normals are not corrected for non-uniform `Size`, so lighting is only approximate then.

Scene extraction (`sentez-render/src/scene.rs`) walks `Workspace` descendants. A skinned MeshPart yields a `SkinnedDraw`
(GPU) and a box *proxy* in `Scene::proxies`. `Scene::cpu_parts()` (real parts plus proxies) feeds the CPU rasteriser, the CPU
triangle builder, picking, marquee selection, the selection outline and F focus, so an Edit-placed mannequin is selected by
click, box and F as the MeshPart (A08). On the CPU the character is therefore drawn as a box of the mesh's size and colour
(A09, an explicit proxy, not a skinned silhouette); the Studio scene key hashes the palette and opacity so pose and fade
changes redraw. Play never writes through the transform tools (`transform_tool.rs` returns early while playing).
Edit mode draws no character; Stop restores the snapshot and the character disappears. When Play creates the character the
Explorer expands Workspace and scrolls to it once.

Format: Models, MeshParts and Bones are existing classes, so saved places need no new reader. The former `CharacterSkin`
attribute on the root is no longer written or read; a place saved with one keeps a plain invisible root and no picture.
Tests: `sentez-render/tests/character_object.rs` (tree, property to render input, delete, hide, fade, pick),
`panels/explorer/tests.rs` (`every_drawn_part_is_a_dom_instance_in_edit_and_play`, `playing_character_is_in_the_explorer_and_edit_has_none`),
`viewport/marquee.rs` (click, box and outline on a placed mannequin), `scene_texture.rs` (CPU key).

Audit of other state that is drawn or runs without a DOM instance: the viewport grid, the selection outline, the transform gizmo and
(F3) the marquee are Studio overlays, declared in `data/config/studio/explorer.toml` `render_only`. Sky and lighting are read from the `Lighting`/`Sky`
instances; the Play camera is `Workspace.CurrentCamera`; the editor camera is mirrored into `Workspace.Camera`. No other render-only
objects were found.

### Movement bindings (P3)

`data/characters/default/movement.toml` is the single movement profile. `third_person` and `roblox` are aliases for `tps_shoulder` and `roblox_classic`. Speeds scale with Humanoid.WalkSpeed relative to `reference_walk_speed`. Default TPS walk/jog/sprint/crouch: 6/16/20/5 studs per second. `data/config/player/player.toml` binds walk to LeftShift, sprint to X and crouch to C. Crouch shortens the movement collision probe, not the visual rig. `Aiming` or `Strafing` on the Humanoid aligns yaw with the camera if AutoRotate is on. Otherwise rotation follows displacement with exponential `rotation_rate`. Ground friction is an additional braking acceleration. Disable unbinds the action and clears movement. Physical keyboard feel has not been verified.

## Live animation overrides

On a new character, add a StringValue named `idle` under `Animate` and parent an Animation with AnimationId `sentez://anim/Dance_Loop` to that value. Each Animation may contain a NumberValue named `Weight`. Missing weights count as one. Entries with zero or negative weight are excluded. Changing AnimationId or removing the slot updates playback on the next heartbeat with the configured fade. The default clip returns when the slot has no eligible choices.

Use `StarterCharacterScripts.Animate` to keep overrides across spawns. See the slot fields in `data/config/player/animate.toml` for the other names. Existing places with the old Animate source keep their own script.

## ControlModule regressions

Reference: Rustudio `1c0e264`, `crates/rustudio-core/src/default_scripts.rs`, keyboard controls.
Each case below failed in `crates/sentez-runtime/tests/character/` before the fix.

- `controls_enable_false_stops_input_and_can_rebind` — `Enable(false)` ignored the argument and left movement active. Disabling clears held input. `IsEnabled()` reports the current state.
- `controls_repeated_disable_preserves_scripted_motion` — another `Disable()` reset movement issued by a script while controls were already off. Only the transition to disabled should unbind.
- `controls_report_input_separately_from_world_direction` — `GetMoveVector()` returned world space. Forward input should stay along local negative Z while the Humanoid follows the camera heading.

## Shoulder camera regressions

Rustudio 1c0e264 fallback controls in `default_scripts.rs` resolve the root independently of PrimaryPart and skip updates without a root. Both tests below failed before the fix in `sentez-runtime/tests/character.rs`.

- `shoulder_camera_accepts_root_without_primary_part` — clearing PrimaryPart while Humanoid.RootPart remained valid raised a transparency error every render step. Use the local Humanoid root as the fallback fade target.
- `shoulder_camera_releases_and_recovers_mouse_on_subject_change` — removing CameraSubject left the mouse locked. For the Sentez shoulder preset, release capture without a usable subject and acquire it again when tracking resumes. This is a local input policy.

## StarterCharacter

New places store the editable mannequin under StarterPlayer as StarterCharacter. Rustudio 1c0e264 resolves a named Model with a Humanoid in play.rs. Sentez supplies the model in the template and clones it on spawn. The explicit primitive rig option is retained for the built-in mannequin. An invalid clone previously destroyed the existing character before reporting failure. The replacement is now prepared first.

Regression tests in sentez-runtime/tests/character.rs cover template persistence, clone isolation, edits before respawn and a non-archivable Humanoid.

### Optional starter content

- Missing StarterCharacter leaves Player.Character nil. A custom LocalScript can assign its own model. LoadCharacter without a template leaves the current character alone.
- Clearing both script folders previously restored five modules and Animate. With the template retained the character can spawn without these scripts. A missing or empty Config no longer causes a startup require error. Errors inside nonempty scripts still surface.
- Regression tests in sentez-runtime/tests/starters.rs cover empty folders, blank module sources and custom players. Studio session tests exercise saving, reopening and repeated Play/Stop after removing every child of StarterPlayer.

### Client startup regressions

Rustudio 1c0e264 uses a PlayerScriptsLoader next to PlayerModule in default_scripts.rs. New places include an editable loader. Removing or disabling it prevents automatic module startup. Existing saved packages without a loader need an explicit update. A custom loader can require the live module itself.

The previous host required the template before LocalPlayer existed, called arbitrary install functions and modified unrelated Config tables. The starters integration suite checks each regression. Camera tracking now uses CharacterAdded, CharacterRemoving, WindowFocusReleased, InputChanged and GetMouseDelta. Viewport size and input remain available without the camera scripts.

### PlayerGui lifetime

PlayerGui and Backpack exist before PlayerAdded. Character loading fills them from StarterGui and StarterPack. When no character loads, the end of the join sequence fills them instead. The first fill keeps objects created by join handlers. Each later character load replaces backpack contents and resets eligible screens. Direct LayerCollector children with ResetOnSpawn disabled keep their identities and running scripts. Disabling StarterGui.ResetPlayerGuiOnSpawn skips subsequent GUI resets. See `sentez-runtime/tests/starters.rs` and `sentez-runtime/tests/character/starter_character.rs`.

### Block character

Right-click StarterPlayer > Use Block StarterCharacter builds an ordinary model from `data/characters/primitive/rig.toml`; Play clones it like any StarterCharacter. The former `RigType = primitive` attribute is no longer read.

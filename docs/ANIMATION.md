# Animation

## Pieces
- `crates/sentez-anim`: clips, `AnimationTrack` state machine, per-bone priority blending, embedded clip library.
- `data/animations/*.toml`: the 43 exported clips of the default character. Regenerate with `cargo run -p sentez-render --example export_clips`; a drift test fails when the files and the glb disagree.
- `crates/sentez-luau/src/api/animation.rs`: `Humanoid:LoadAnimation`, `Animator`, `AnimationTrack` for Luau. Tracks write `Bone.Transform`; the renderer reads it as a delta from the bind pose.
- `data/gameplay/animate.luau` + `data/config/player/animate.toml`: the default `Animate` LocalScript in StarterCharacterScripts.

## Add a clip
1. Put it in the character glb (or add a new `.toml` in `data/animations/` with the same schema as the exported ones).
2. Play it: `a.AnimationId = "sentez://anim/<ClipName>"; humanoid:LoadAnimation(a):Play()`. Unknown ids print a warning and give an empty track.
3. Use it in Animate: add a band (`[[standing]]`, ordered by reference speed) or a state entry (`[states.<HumanoidStateType>]`) to `data/config/player/animate.toml`.

## How Animate works
- Locomotion: the bands of `standing` (or `crouching` while the Humanoid attribute `Crouching` is set) play together; the two neighbouring bands of the measured ground speed cross-fade continuously, so no speed threshold exists to flicker around. Each band's playback speed is real speed / reference speed, clamped.
- States: Jumping → Jump_Start then Jump_Loop, Freefall → Jump_Loop after a short delay, Landed → Jump_Land (cut short when the character moves), Seated, Dead (holds its last pose), Climbing (one clip whose speed follows the vertical speed; there is no dedicated climb clip).
- Tracks use priority Core, the lowest. Any user track with Idle or higher wins the bones it animates.
- Delete the Animate script and the character still spawns and moves, in its bind pose.
- Animate reads its settings through `Players.LocalPlayer.PlayerScripts.Config`; if that module is deleted or fails to load, Animate warns once per spawn in Output (script name, Config and the error) and the character stays in its bind pose. Deleting Animate itself is silent.
- Known limits: the bands are not phase-synchronised, and the reference speeds in the toml are estimates not tuned by eye.

## Movement integration

The TPS standing bands reference 6, 16 and 20 studs/s for walk, jog and sprint. Crouch uses 5 studs/s and the Humanoid `Crouching` attribute. When retuning `data/characters/default/movement.toml`, check `data/config/player/animate.toml` too. The reference speeds are not tuned by eye and bands are not phase-synchronised. The latest shoulder-camera captures and the no-Animate control are tabulated in TURN-NOTES.md.

## P5 lifecycle check

The native avatar builder copies Animate on each load. Humanoid state events now come from Rust; the editable animation policy and the Rust blender were not replaced. Restore on StarterPlayerScripts restores Animate as well. The deletion test checks movement, zero tracks, then tracks after restore.

Run `SENTEZ_REQUIRE_GPU=1 cargo test -p sentez-render --features gpu --test gpu_skinned animate_walk -- --nocapture`. With Mesa lavapipe, both ten-element changed-pixel vectors after P5a, P5b and P5c matched the P4 shoulder-camera table in TURN-NOTES.md. This measures consecutive pixel differences, not byte identity or the naturalness of movement.

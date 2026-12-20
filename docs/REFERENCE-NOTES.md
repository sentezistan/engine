# Reference notes: animation, humanoid, movement, camera, input

Clean-room notes. They record behaviour in our own words, no code. The reference (rustudio v0.10.x, GPL-3.0) is read for
behaviour and edge cases only; where it is wrong or missing, Sentez follows Roblox instead. Scope: what was actually
read is listed per section, and anything not read is marked as such.

## Animation (read: `src/selftest/anim.rs`, `crates/rustudio-core/src/default_animate.luau`, `crates/rustudio-engine/src/runtime_ext.rs` event routing)

| Area | Behaviour to implement |
|---|---|
| Fade in | `Play(fadeTime, weight, speed)` raises WeightCurrent linearly from its current value to WeightTarget over fadeTime. fadeTime 0 snaps in at the next step. |
| `AdjustWeight(w, fade)` | Moves WeightTarget; WeightCurrent follows linearly over the given fade. A track that is not playing keeps no weight change. |
| `Stop(fade)` | IsPlaying turns false at once, but the track stays in `GetPlayingAnimationTracks` while its weight fades toward zero; `Stopped` fires at the call, `Ended` only when the fade finishes. `Stop(0)` removes the track immediately and keeps WeightCurrent, so a later `Play()` snaps in at that weight. |
| Natural end of a non-looped clip | IsPlaying turns false, `Ended` fires after the fade-out, and the track is still listed until then. A non-looped track parked at its end with speed 0 counts as ended and fades out. |
| `Destroy` | Removes the track from the list after its current fade; it must not leave a ghost. |
| Restart | `Play(0)` on an already playing track restarts it from time zero (used for repeated shots). |
| TimePosition | Writes wrap by Length for looped clips and clamp to `[0, Length]` otherwise; negative values wrap from the end. |
| Speed | Negative speed plays backward; a looped backward track wraps at zero and fires both end keyframes before `DidLoop`. Landing exactly on zero does not fire the endpoints until the next step crosses it. |
| Events order at loop end | marker signals, keyframe names (including the implicit `End`), then `Stopped`/`DidLoop`. Within a loop the keyframe list repeats in order. |
| Blending by priority | Tracks are grouped by priority (Core < Idle < Movement < Action < Action2..4). A higher group takes its total weight first (capped at 1); the rest flows to the next group down. Inside one group the tracks are a weighted average. Example: Core 1.0, Idle 0.5, Action 0.5 leaves Core at 0, Idle 0.5, Action 0.5. Two same-priority tracks with weights 0.2 and 0.3 average with weights 0.4 and 0.6. |
| Per-bone result | Only bones a track actually animates participate; a bone no track touches goes back to its bind transform. |
| Easing | Keyframe poses carry an easing style and direction (Constant, Linear, Cubic, Bounce, Elastic...) applied per segment. We implement Linear and Constant first and reject others loudly. |
| Unresolvable animation | An unknown or unloadable AnimationId yields a track with Length 0, WeightCurrent 0 and WeightTarget set by Play; it must not throw. A cap exists on simultaneously playing tracks (reference stops listing at 257). |
| Signals | `KeyframeReached`, `GetMarkerReachedSignal(name)`, `Stopped`, `Ended`, `DidLoop` exist only on AnimationTrack. |
| Sampling | The reference samples curves at 1/30 s and interpolates between samples. We sample exactly at the frame time instead; this is a deliberate difference. |

Gaps and mistakes noticed: the reference default Animate sets every clip to Core priority, which makes user Action
tracks the only way to override it and prevents Idle/Movement layering; Sentez uses Core for Animate output and
documents that user tracks at Idle or above win. The reference Animate picks walk vs run with a single
`speed >= WalkSpeed` test, which flickers around the threshold; Sentez blends by speed bands instead.

## Humanoid (read: header and constant comments of `crates/rustudio-physics/src/humanoid.rs`, `crates/rustudio-player/src/play_humanoid.rs` header)

- The reference models the Humanoid as forces on the root (ground velocity gain, yaw servo, altitude PD controller against
  hip height). Sentez uses a kinematic capsule and does not copy that model; only the observable outcomes matter.
- Observable state timers: Jumping lasts about half a second before Freefall; Landed about 0.05 s before Running;
  FallingDown about 3 s; Ragdoll about 5 s with an early exit by Jump after 2 s or when speed is nearly zero.
- Jumping leaves the ground at slightly above the nominal jump velocity (a few percent), and jump is refused after the
  character has been off the floor for a short grace period.
- Swimming flattens the desired velocity when nearly horizontal and zeroes tiny speeds; climbing moves slower than walking.
- A character that is moving the camera-relative way turns toward its heading at a fixed gain rather than snapping.
- Not read in detail: the full state-transition table, Seat handling, network ownership. Sentez derives these from
  Roblox documentation and our own tests.

## Humanoid:Move semantics (from Roblox docs and the default Animate; the reference body was not read line by line)

`Move(direction, relativeToCamera)` sets MoveDirection for the next physics step; its length is clamped to 1 and
the speed is WalkSpeed times that length. When `relativeToCamera` is true the vector is rotated by the camera yaw.
The value persists until changed. `MoveDirection` reads the last accepted value.

## Camera and input flow (read: `crates/rustudio-engine/src/mouse_lock.rs` header only)

- The reference runs Roblox's own PlayerModule camera scripts rather than a native SpringArm, so it offers no
  collision-aware shoulder camera to learn from. Sentez writes its own.
- Mouse lock: while locked the cursor is hidden and held at the view centre; releasing it must not jump the cursor.
  On platforms where a real lock is unavailable, confine the cursor and restore it on release.
- Mistakes to avoid: on X11/Windows a lock is only a confine, so relative mouse motion must come from deltas, not from
  distance to the centre.

## Open items

- The reference's keyframe sampling interval and easing curves are measurements of Roblox Studio; ours are computed
  directly and tested numerically, not matched.
- Humanoid transition table and Seat behaviour need a second reading pass before P5.

# Play camera

The top-level settings in `data/config/engine/camera.toml` are for the Studio editor. `[play]` is read by CameraModule and CameraProjection. Default `tps_shoulder` uses the Custom camera type. Set the StarterPlayer attribute `CameraPreset` to `orbital_classic` before spawning to use the classic orbit path. This is independent of `CharacterFeelPreset` (`roblox_classic` or `tps_shoulder`, see CHARACTER.md). Follow and Orbital retain their classic behavior; Fixed and Scriptable keep the assigned camera frame.

- Move the mouse for yaw and limited pitch. Play requests LockCenter and hides the cursor. Studio releases capture when unfocused or when a popup or text field has focus. Blur clears aim. Q swaps shoulders. Hold right mouse to aim: smoothstep shifts the arm from 8.5 to 5.4 studs and FOV from 70 to 48, reducing shoulder offset and sensitivity. X while moving widens FOV toward 80. C lowers the pivot.
- The pivot follows horizontal motion faster than vertical motion and resets after teleports. A sphere of radius `probe_radius` is swept toward the displaced eye, excluding the local character. The arm cannot extend beyond a hit; it settles toward the safety margin and recovers more slowly. At very short distances LocalTransparencyModifier fades the skinned character. This uses alpha blending, not order-independent transparency.
- The camera script runs in Luau; Rust provides the existing Rapier Spherecast, input bridge and rendering. The standalone viewer is not the Studio Play viewport. Physical mouse feel and native window-manager cursor behavior remain unverified.

Run `cargo test -p sentez-runtime --test camera` and `SENTEZ_REQUIRE_GPU=1 SENTEZ_SHOTS_DIR="$PWD/shots" cargo test -p sentez-render --features gpu --test gpu_skinned shoulder_normal_wall_ads -- --nocapture`. Evidence: TURN-NOTES.md.

## P5 input and lifetime

The native Players service calls the camera hook after motion is attached and disconnects both on character removal. Deleting PlayerModule disables the default camera, not spawning. Removing only ControlModule leaves CameraModule active. CameraProjection is installed by ClientBootstrap; it is independent of the optional control policy.

Studio's key_gate still removes shortcut presses before `LuauRuntime::input`. Native UserInputService and ContextActionService dispatch the remaining events. Blur clears keyboard state and invokes the Luau aim-reset hook. The mouse ray filters the local character's descendants. No physical-device or native pointer-lock verification was performed.

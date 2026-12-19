# Audit (build 16)

Scope of this pass: what was actually read, measured and fixed. Items not listed here were **not audited**; see "Not done".
Reference: rustudio v0.10.4 (`a57bc23`), read only.

## Findings with evidence

| # | Finding | Evidence | Fix | Test |
|---|---|---|---|---|
| 1 | Roblox API dump (7,783,035 bytes) embedded in the binary, parsed by `sentez-types/build.rs` and at runtime, plus a network updater script | `data/api/api-dump.json`, `build.rs`, `scripts/update-api-dump.sh` at `1e7bdb3` | Own schema `data/schema/*.json` (2,428,207 bytes in total); dump, updater and build access removed | `crates/sentez-reflection/tests/schema.rs` (counts >= baseline 955 classes, 664 enums, 3846 properties, 3462 functions, 854 events, 21 callbacks, 3795 enum items) and the existing Studio property-row test, now reading the schema |
| 2 | The character controller kept 13 gameplay constants as literals in `movement.luau` (step 1.1, probe 1.4 x 3.6 x 1.4, skin 0.02, snap 0.08, ceiling 2.3, turn rate 24, jump scale 1.06, MoveTo 8 s / 0.5, climb 0.7, step 1/120, frame cap 0.25) | code reading | `data/config/character_feel.toml`, surfaced as `engine.feel` | `crates/sentez-runtime/tests/feel.rs` |
| 3 | Horizontal velocity was set instantly: no acceleration, deceleration, air control, coyote time or jump buffer; the sub-step loop carried a partial step per frame so results depended on frame time | code reading (`advance`, `left`/`step` loop) | accumulator with fixed step; presets | `same_distance_for_fixed_and_variable_frame_times`: 14.6437 studs in 1 s at 30, 60 and 120 Hz; uneven frame times within 0.6 stud |
| 4 | Model import did not exist (OBJ was only a header check in the Asset Manager) | `docs/ASSETS.md` before | `sentez-import` | `crates/sentez-import/tests/import.rs`, 12 tests |
| 5 | Two legacy Luau tests assumed instant movement and silently pinned the default feel | failure after finding 3 | tests select the `roblox` preset explicitly | `crates/sentez-luau/tests/runtime.rs` |

Measured feel values are in `docs/CHARACTER.md`.

## Not done (no claim is made)

* Side-by-side rustudio comparison (render loop, Explorer/Properties smoothness, shadows, MSAA, sky) and lavapipe screenshots: not produced in this pass.
* Stress scenarios (spawn per frame / per millisecond, 10k-100k parts), profiles, instancing / culling / LOD / sleeping-body work: not started. `docs/PERF.md` therefore has no new numbers; its existing figures are from the previous build.
* Property-based tests for the Edit/Run/Play/Pause/Stop machine, save/load, undo/redo, selection and script lifecycle: not written. No new logic bug was found there because it was not examined.
* Remaining Rust literals outside the reflected-name audit scope (colours, sizes, texts, render parameters): not inventoried beyond `scripts/audit-data.py`.
* Crate-boundary clean-up and dead/duplicate code review: not done.

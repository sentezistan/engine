# 1,200-part Studio profile

The Studio profile reports individual redraw and Play tick samples as a mean,
p95 and count. It excludes the first panel draw. The historical table below
uses elapsed time for a whole loop and does not contain per-tick percentiles.

Reference Explorer caches its flattened visible order. At 038dfb2 Sentez cached the walk but cloned all rows and rebuilt selection order each frame. Reuse both vectors while the revision, project epoch, filter and expansion set match. Properties now retains its merged groups by selection, project epoch and revision; category filtering uses an iterator rather than a new vector. These are structural allocation reductions, not a heap trace.

Linux sandbox, Rust 1.100.1 optimized development profile with debug symbols off. Run `cargo test -p sentez-studio studio_profile -- --ignored --nocapture` and `cargo run -p sentez-studio -- bench --sizes 1200 --frames 8`. Headless egui 350×650, one warm-up then 100 redraws; Play averages 60 simulation steps. Home time measures initialization, not a native window. Each column is one run, so do not attribute system or physics variance to panel caching.

| milliseconds | before | after |
|---|---:|---:|
| Home initialization |28.2239|38.5155|
| Explorer |0.0482|0.0492|
| Properties |0.1363|0.0885|
| Play startup |30.3450|14.0910|
| Play tick |14.6052|17.6770|

1280×720 Mesa llvmpipe (LLVM 15.0.6), blocking software rendering, 78 draws and 555576 triangles. Not interactive hardware performance.

| Parts | Extract | Idle update | Frame mean | Frame p95 | GPU | Draws | Instances | Triangles | Physics sync | Physics step |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1200 | 1.95 ms | 0.000 ms | 2928.91 ms | 11845.76 ms | 2925.89 ms | 78 | 1201 | 555576 | 9.51 ms | 2.04 ms |
| 1200 | 1.69 ms | 0.000 ms | 2881.09 ms | 11818.54 ms | 2879.48 ms | 78 | 1201 | 555576 | 5.22 ms | 1.31 ms |
Rows: before, after. GPU tail latency remained high; no claim of faster Play or startup.

Re-run after warming shader caches before comparing hardware. The profile is ignored in ordinary CI because wall-clock values are host-dependent.

## Native window, 1,200 blocks — software Vulkan only

`CARGO_PROFILE_DEV_DEBUG=0 cargo build -p sentez-studio` then `xvfb-run -a /usr/bin/python3 scripts/window-profile.py` (python3-xlib, libXtst, Mesa lavapipe/llvmpipe LLVM 15.0.6, Xvfb 1280×1024, Rust 1.100.1). The baseline is 85b0747, after camera and selection fixes. Same 40×30 grid, default camera, XTest relative motion while holding RMB. Not the headless scene above. This is a single run on each version; **not hardware GPU, monitor scan-out or physical input latency**.

| Observable, ms | Before mean | Before p95 | After mean | After p95 |
|---|---:|---:|---:|---:|
| Changed viewport frames | 77.40 | 93.17 | 58.56 | 64.15 |
| Isolated input to first changed pixels | 87.07 | 96.15 | 74.53 | 87.46 |

XGetImage samples an interior 100×80 patch every ~2 ms plus readback overhead. Frame gaps are between distinct pixel samples in eight seconds of continuous movement (first three intervals excluded; 99 before, 132 after). Input delays use 24 alternating isolated ±7-unit motions and a 350 ms pause after each response. Nearest-rank p95. No measured regression in these four statistics. UI compositing, scheduling and X server polling are included. These measurements used 0.48 scale on software and 0.60 on hardware with a 260 ms idle delay. Current dynamic resolution uses 0.48 on software and 0.85 on hardware, returning to full resolution after 150 ms with at least 120 ms between switches. Hardware frame times for these settings remain unmeasured. Off-screen panel drags cannot change the camera key. GPU uploads compare packed bytes after culling and transparent sorting, while selection uses a separate pass. Both renderers respect Lighting.GlobalShadows; the empty-model test starts false and Baseplate explicitly sets true.

Idle investigation: a title command triggered another repaint on every frame under Xvfb. Caching the sent title reduced Studio CPU ticks over a two-second stationary hello-world sample from 594 to 0. Active capture requests continuous redraw. X11 F9 on/off changed 44,451 then 0 bytes versus the reference crop. The graph shows application update intervals, not the external visible-frame measurements. Vsync uses AutoVsync (AutoNoVsync when disabled), requested queue latency one frame. Release opt-level 3, thin LTO; dev optimizes rapier3d, egui, egui-wgpu, image, wgpu and wgpu-core.

For repeat runs keep the display geometry, adapter, settings and build profile identical. The harness also reports per-process user + system CPU ticks during a two-second pause; this is separate from frame and latency sampling. No hardware or cross-platform timing was collected.

## Physics query sync, 10,000 Parts (headless, no GPU)

`cargo test -p sentez-physics --release --test query_perf -- --ignored --nocapture --test-threads=1`, Rust 1.100.1, Linux 6.1 x86_64, Intel Xeon @ 2.60GHz (4 vCPU, shared sandbox). 10,000 anchored Parts in a 22×22×21 grid, one raycast along +X, 100 repeats. Median of 3 runs. Before = d315217 with the same test file copied in (git worktree); after = 0700065 and later.

| Case | Before (d315217) | After (0700065) |
|---|---:|---:|
| First query (full build), ms | 41.86 | 45.40 |
| 100 repeat queries, nothing changed, total ms | 3227.95 | 0.052 |
| 100 queries, one Part moved right before each, total ms | 3490.64 | 3587.20 |

Runs: before first 47.26 / 41.86 / 41.51, repeat 3375.41 / 3222.67 / 3227.95, moved 3501.86 / 3445.81 / 3490.64; after first 45.91 / 42.23 / 45.40, repeat 0.052 / 0.048 / 0.055, moved 3587.20 / 3365.33 / 3718.69.

The skip only helps when the DataModel did not change. When a Part is moved before each query the DataModel revision changes, so `PhysicsWorld::sync` still walks all 10,000 Parts (about 35 ms per query) and no gain was measured (3.49 s vs 3.59 s is within run-to-run spread, 3.37-3.72 s). The after-version does reflect the moved Part in the query (the before-version did not without a step), so those two moved numbers are not the same work. The first query is within noise of before.

## 10,000 Parts through Studio, headless (no GPU, no drawing)

`cargo test -p sentez-studio --release --bins scale -- --ignored --nocapture --test-threads=1` (`crates/sentez-studio/src/bench/scale.rs`; `SENTEZ_SCALE_PARTS` overrides the count). Same machine as above (4 vCPU shared Xeon 2.60GHz, Rust 1.100.1), built with `CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16` to fit the sandbox build time (opt-level 3 kept; not the shipped thin-LTO binary). The place is `bench::scene::build(10000)`: 10,001 Parts, 90% anchored, the rest fall onto a floor. Median of 3 process runs, real size 10,000 (nothing reduced). No GPU or window involved, so none of this says anything about frame drawing.

| Step | Median ms | Runs |
|---|---:|---|
| Build the place in memory | 31.97 | 32.56 / 31.97 / 28.66 |
| Save to JSON (10.6 MB file) | 124.45 | 129.62 / 124.45 / 113.28 |
| Load from JSON | 75.46 | 98.56 / 75.46 / 71.02 |
| One undoable edit of all Parts | 9.17 | 10.10 / 9.17 / 8.34 |
| Undo it | 24.64 | 26.63 / 24.64 / 20.30 |
| Redo it | 16.86 | 18.62 / 16.86 / 14.45 |
| Play start (`EditorSession::play`) | 130.96 | 133.45 / 130.96 / 123.66 |
| Play tick, first 30 frames (idle script, bodies falling) | 136.84 | 136.84 / 138.20 / 135.26 |
| Play tick, one Part moved by a script each frame | 106.15 | 107.84 / 106.15 / 103.02 |
| Play stop | 15.47 | 16.50 / 15.47 / 13.89 |
| Physics first sync (`PhysicsWorld::sync`) | 58.68 | 58.68 / 58.68 / 54.82 |
| Physics step alone, mean of 20 | 12.75 | 12.55 / 13.23 / 12.75 |
| Luau step, Edit mode, one Heartbeat handler, no physics | 0.016 | 0.018 / 0.016 / 0.015 |
| Explorer, Workspace expanded, first draw | 12.78 | 14.07 / 12.78 / 11.97 |
| Explorer, steady draw, mean of 20 | 0.070 | 0.077 / 0.070 / 0.068 |

A Play frame (106-137 ms) is far above the standalone physics step (12.75 ms). A temporary timer inside `LuauRuntime::step` (not committed) split a frame as roughly 55-63 ms in `physics_step::advance`, 0.2 ms animation, 38-44 ms in the remaining Heartbeat/RenderStepped/scheduler part and about 1 ms in the DOM pump. Explorer is not a hot spot at this size (rows are virtualised). The Luau step number has no heavy script; it only bounds the engine overhead.

## Incremental physics sync (after the 10,000 Part probes above)

`DataModel` now keeps a journal of property sets (`property_changes_since`, limit in `data/config/engine/default_services.toml`) and `PhysicsWorld::sync` re-reads only the Parts whose properties were set. It walks the whole Workspace instead when anything structural happened (parenting, creation, destruction, attributes, tags, place metadata), when joints or no-collision pairs exist, when the journal no longer reaches the last sync, or when the model is a different one than the world last saw. Same machine, same commands, median of 3 runs.

| Case | Before | After |
|---|---:|---:|
| 100 raycasts, one Part moved before each, total ms (query_perf, thin-LTO release) | 3587.20 | 174.12 |
| Play tick, first 30 frames, ms (scale, LTO off) | 136.84 | 21.94 |
| Play tick, one Part moved by a script each frame, ms | 106.15 | 23.10 |

After runs: moved queries 177.72 / 174.12 / 166.27; idle tick 23.21 / 21.87 / 21.94; script tick 23.10 / 23.32 / 22.65. Unchanged within noise: physics first sync 58.68 → 67.06 (runs 58.62 / 82.97 / 67.06, full walk is still used for the first sync), physics step alone 12.75 → 13.88, Play start 130.96 → 140.59 (runs 140.59 / 132.65 / 147.82), Play stop 15.47 → 14.55. The first-sync and Play-start spread (up to 83 ms) means no claim in either direction. The remaining ~22 ms per Play frame was not profiled further; the spatial index is still rebuilt after any moved Part (`QueryPipeline::update`).

## Spawn each frame (`scale_spawn_each_frame`, 5,005 Parts, `Heartbeat` runs `Instance.new('Part', workspace)`)

Same commands as the tables above (release, LTO off, one run each; the probe file of 47c2fe9 was copied into the fafe3b4 worktree because that commit does not have it). Mean ms per frame over 20 frames, GPU not involved.

| Stage | fafe3b4 | 47c2fe9 |
|---|---:|---:|
| `EditorSession::tick` | 8.94 | 8.70 |
| `SceneCache::refresh` (scene extract and key) | 14.47 | 13.48 |
| Explorer draw | 3.67 | 3.19 |

A second run of 47c2fe9 gave 10.07 / 15.75 / 4.25, so the two commits are the same within noise: the incremental sync does not help when a Part is created every frame (creation is structural and falls back to the full walk). The two most expensive stages are the scene refresh and the tick.

### After: scene refresh keeps each Part's draw record (0c42390)

`SceneCache::refresh` used to extract and hash the whole Workspace whenever the revision moved. `sentez_render::Extractor` now recomputes only the instances the DataModel journal names (skinned meshes are always redrawn, a journal gap means a full extract) and the scene key reuses per-Part hashes. Same probe, release, LTO off, three interleaved rounds on one machine, ms per frame:

| Stage | 47c2fe9 (runs / median) | 0c42390 (runs / median) |
|---|---:|---:|
| `SceneCache::refresh` | 15.15 / 15.87 / 14.63, 15.15 | 4.47 / 4.56 / 4.29, 4.47 |
| `EditorSession::tick` | 9.47 / 9.91 / 9.11, 9.47 | 9.30 / 9.06 / 8.30, 9.06 |
| Explorer draw | 4.18 / 4.38 / 3.90, 4.18 | 3.82 / 4.07 / 3.50, 3.82 |

Tick and Explorer are unchanged within noise. Temporary timers (not committed) split the remaining ~4.4 ms of the refresh as about 2.3 ms for the walk and clones of 5,000 records and 1.6 ms for the skinned character, plus about 0.3 ms for the key. A dense-array variant of the record store was measured (4.19 median against 4.47) and dropped as noise. Temporary timers on the tick (~7.3 ms inside `runtime.step` in this probe): `PhysicsWorld::step` 4.6 ms, of which the rapier pipeline is 4.3 ms (240 Hz, four sub-steps per 60 Hz frame); the spatial index rebuild 0.8 ms, once or twice a frame; animation 0.2 ms; Heartbeat 0.13 ms. Passing no query pipeline to the rapier step was tried and moved the pipeline from 4.3 to 3.8 ms, so it was not kept. The rapier step cost was not profiled further.

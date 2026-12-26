# Build 18 — baseline fe36872

Varsayım: BasePart'ta `Visible` özelliği yok; "Visible=false" için `Transparency >= 1` kullanıldı.
Varsayım: görsel ölçek `MeshPart.Size` (eksen başına), `Color` tint olarak, `Material` ve `TextureID` skinned yolda okunmuyor (CHARACTER.md).
Varsayım: CPU yolu karakteri iskeletli çizemez; `Scene::proxies` kutu vekili çizilir (A09).
Varsayım: eski `CharacterSkin` özniteliği artık okunmuyor; Play anlık görüntüsü kaydedilmediği için geriye dönük okuma eklenmedi.

| Task | Status | Evidence |
|---|---|---|
| G1 Character as MeshPart in the DOM (A08, A09, A29) | **done except item 9 (lavapipe pixel rerun not run this session)** | `sentez-render/tests/character_object.rs`, `viewport/marquee.rs`, `panels/explorer/tests.rs`, `scene_texture.rs`; `docs/CHARACTER.md` |

# Build 17 — baseline 3e76985

| Task | Status | Evidence |
|---|---|---|
| 0a Audit script (Rust + Luau), allowlist, CI gate | **done** (gate is a per-file ratchet until zero) | `scripts/audit-data.py`, `scripts/test-audit.py`, `data/config/audit_{allow,baseline}.toml`, `.github/workflows/ci.yml`; baseline 1680, `docs/audit-violations-baseline.txt` |
| 0b Move character/camera/input/rig values to data | **partly**: block rig, player names/keys/camera/spawn, feel epsilons; Luau violations 105 → 1; Studio panels and render values not moved | `data/config/player.toml`, `data/characters/primitive/rig.toml`, `primitive_rig.rs` tests; 1680 → 1527 |
| 0c Remaining violations to zero | **not done**: 1527 remain (studio 772, render 406, luau 161 ...) | `docs/AUDIT.md` |
| 1 Real `require` chain, PlayerModule, Config, no `bootstrap` list | **done**; `--!strict` annotations not done (no `luau-analyze`) | `docs/CHARACTER.md` "Module graph", 6 new tests in `character.rs` |
| 2 Skinned mannequin render and spawn | **not done** (no GPU skinning, no Import 3D integration) | importer and rig table only |
| 3 Animation core and Animate | **not done** | `animate.luau` still only mirrors the state |
| 4 Camera/character controls (UE style) | **not done** beyond the earlier feel presets | `docs/CHARACTER.md` |
| 5 Logic-error sweep | **partly**: bugs found while converting (see CHARACTER.md), circular `require` fixed, `move_to_timeout` ignored | tests in `character.rs` |
| 6 Organisation, stress, rustudio comparison | **not done** | no PERF numbers produced |
| Hardware GPU, keyboard/mouse feel, animation look | not verified | no hardware in the sandbox |

# Build 16 — baseline 1e7bdb3

Behavior reference: rustudio v0.10.4 a57bc23, read only. No external code, shaders or assets from it. Third-party asset: Quaternius UAL1 (CC0, CREDITS.md).

| Task | Status | Evidence |
|---|---|---|
| 1 Organise / optimise / audit | **partly**: schema ownership and hard-coded feel constants only | `docs/AUDIT.md` lists what was not done (comparison, stress, PERF numbers, state-machine property tests) |
| 2 Own schema | **done** | `data/schema/*.json`, `tools/convert_api_dump.py`, `schema.rs` tests, `docs/SCHEMA.md`; dump, `data/api`, updater removed |
| 3 3D import | **partly**: importer, skeleton, clips, validation done; Studio integration, collision, instancing, GPU skinning not done | `crates/sentez-import` 12 tests incl. UAL1 65 joints / 43 clips; `docs/ASSETS.md` |
| 4 Default character | **partly**: assets, retarget table, feel presets and measurements done | `data/characters/default/{UAL1_Standard.glb,rig.toml}`, `feel.rs` tests; everything else in 4a-4g open |
| Hardware GPU, real keyboard/mouse feel, animation naturalness | not verified | no hardware in the sandbox |

# Previous audit (build 14)

## Viewport pass — build 14 baseline 3f944de

Behavior reference: rustudio v0.10.4 a57bc23, read only. No external code, shaders or assets imported.

| Item | Status | Evidence |
|---|---|---|
| Camera and capture (65531d5, runtime integration refined in 10856f4) | Implemented; native device feel unverified | Integration and lifecycle tests; Xvfb before, 24 settled samples and after all (610,500). No claim of sub-frame stability or native Windows, macOS or Wayland testing. |
| Selection (85b0747) | Implemented; GPU fill verified in software | Model, multi-part, hidden part, changed secondary ID and mixed mesh tests. Identical-camera pair in shots/gpu-selection-{off,on}.png: 1,943 different pixels. |
| Frame pacing and graph (10856f4) | Verified on Xvfb/Mesa only | PERF.md: 77.40 → 58.56 ms mean frame interval; 87.07 → 74.53 ms mean isolated input delay. F9 toggle, stationary CPU sample, shadow reuse and unchanged upload tests. |
| Hardware GPU, physical keyboard/mouse and native cursor lock | Code written, not verified | Virtual X11 input and software Vulkan cannot establish hardware behavior. |
| Publication | Check Actions against the exact main SHA | CI and release are external to this commit. Do not infer a successful release from local checks. |

## Previous audit

# Sentez audit — build 13 baseline ebf66b3

Read-only behavior reference: rustudio v0.10.4 a57bc23. No assets or source imported.

| Finding | Root cause | Change / evidence |
|---|---|---|
| Avatar shrinks during rotation | Repeated transpose-as-inverse on non-unit axes amplifies rounding; Size did not change | Rigid pivot and normalized interpolation. Baseplate WASD: LowerTorso axis 0.9381 at frame 40, RightFoot axis zero by frame 9999 before fix. Test checks local offsets, sizes and finite axes. |
| Reported desktop crash | No independent native panic in the headless reproduction; the captured backtrace was the rigidity assertion | Studio panic hook writes a forced trace under Sentez/logs in the user state directory and displays the location. Native dialog not manually exercised. |
| Earlier: script completion and reference persistence | Editor and serializer gaps | Script editor and place round-trip tests |
| Earlier: character lifecycle, input, camera | Player lifecycle and input routing | Gameplay modules, runtime obby/tilted spawn tests; physical keyboard feel unverified |
| Earlier: Pause and Run behaved as Play | Shared client event path | Server-only Run and held-key release on pause |
| Earlier: slow large scenes | Repeated tree and property collection | Revision caches; see PERF.md |
| Crowded Home form | One column mixed recent files and templates | New/Open/Recent rail, responsive cards and empty state |
| Flat asset catalog | Only a selected item decoded, no drag payload | Folder filters, cached thumbnails, details, usage links and Content drops |
| Missing modeling actions | Placeholder pruning removed menu entries | Model commands, grid and flag tools, formatter, local import and geometry export |
| Launch silently opens a place | EditorSession::new always instantiates the first template | Home, folder validation, native picker and recent history implemented; native desktop interaction not tested |
| Stop restores the tree but not edit history | PlayState stores only model and runtime | Isolated edit state; Stop regression test |
| Default controls have no editable source instance | gameplay.rs evaluates seven sources directly | Template instances, visible Play fallback, same-name precedence and restore action |
| Sky IDs have no effect on scene | API exposes six ContentId faces; scene.rs only reads orientation | Typed built-in IDs, eight GPU image layers, celestial controls and lavapipe pixel comparison |
| No project asset index | Studio session only stores place path | Docked offline catalog with image preview, import, usage selection and content picker |
| Placeholder file commands | menus.toml lists disabled actions | Pruned disabled commands and empty groups |


Historical API audit: 385 → 0 reflected production Rust literals within scripts/audit-data.py scope. See GAPS.md for platform differences. Release requires remote CI and artifacts.

## Reproduction index
The reference ENGINE-GAPS distinguishes measured control-place behavior from unsupported features. We use a local Baseplate instead. `scripts/shots.sh` reproduces `rigid-play.png`, `starter-instances.png`, `home-{720x560,1100x720,1600x900}.png`, `assets-{900x580,1400x800}.png`, and `model-actions.png`. During verification the initial asset pane inherited a horizontal layout and panicked on folder indentation; forcing vertical child layouts fixed it. `render_populated_browser` now exercises grid and list. The reference was read only, not executed. The captures are Sentez egui software rasterizations; GPU regression checks use a separate renderer harness.

Local Linux validation: `scripts/check.sh` (including warnings-as-errors Clippy) passed. The variable-step test checks every one of 10,000 frames, including pairwise axis orthogonality and actual movement, turn and jump. `SENTEZ_REQUIRE_GPU=1` with the lavapipe ICD passed 10/10 GPU tests, including sky-property capture and resize. This is not a physical mouse, keyboard or native dialog test.

## Animation evidence (lavapipe, `SENTEZ_SHOTS_DIR=shots cargo test -p sentez-render --features gpu --test gpu_skinned`)
Pixels that differ between consecutive 480x360 frames (silhouette in both frames counts, so the number can exceed the mannequin's own 2515 pixels).

| Shots | Scenario | Changed pixels per consecutive frame |
|---|---|---|
| `anim-track-00..09` | Walk_Loop track played by script, 4 ticks between frames | 3527, 2655, 2736, 2827, 2816, 2718, 2577, 2581, 2606, 2605 (first frame includes the fade-in) |
| `anim-walk-00..09` | Play, W held, Animate running, 3 ticks between frames | 2305, 2379, 2569, 2485, 2610, 2588, 2385, 2723, 2745, 2429 |
| `anim-walk-noanimate-00..09` | Same with Animate deleted (character slides in bind pose) | 16, 161, 254, 156, 154, 173, 160, 423, 444, 172 |
| `anim-idle`, `anim-jump` | Idle vs 14 ticks after Space | 118806 (the camera also rises with the jump) |

Verified numerically and by looking at the images: the walk frames show alternating legs, the jump frame an airborne pose. Not verifiable here: real GPU, real keyboard, how it feels.

Not done in this turn: P3 (movement presets), P4 (shoulder camera), P5 (Rust port of Players/Humanoid/Input). See the delivery summary.

## F3 — Edit marquee

| Capture | Setup | Result |
|---|---|---|
| `marquee-select.png` | Obby, Xvfb 1360×820 Studio window, Vulkan lavapipe, xdotool primary drag (370,185) → (810,493) | 369013 changed pixels (ImageMagick AE, whole window before vs held); after release Explorer highlighted six rows and Properties showed six selected. |

`explorer.toml` → `[marquee]`: `intersect = true` uses intersection with the screen-aligned bounds of projected part corners; false requires every corner inside. Shift or Ctrl/Cmd toggles hits relative to the starting selection. Projection, partial inclusion, locked and search-filtered parts, toggle and undo/redo covered by unit tests. `scripts/check.sh`: 444 passed. Software rendering and synthetic input only; his doğrulanamadı.

## P3–P4 — movement and shoulder camera

P3 `scripts/check.sh`: 447 tests. Includes classic speed, braking, air control, low vs high step, coyote, jump buffer, crouch, sprint, focus loss, rotation and fixed step. P4 software Vulkan (lavapipe), GPU skinned test, 480×360, shadows disabled. Camera comparison includes animation differences; not an isolated camera-only pixel metric.

| Capture | Eye (studs) | FOV | Changed pixels vs normal |
|---|---|---:|---:|
| `cam-shoulder-normal.png` | 1.650, 8.143, 8.095 | 70 | — |
| `cam-shoulder-wall.png` | 0.594, 6.484, 2.915 | 70 | 100748 |
| `cam-shoulder-ads.png` | 1.050, 7.197, 5.143 | 48 | 153996 |

| New shoulder-camera capture | Consecutive changed pixels |
|---|---|
| `anim-walk-00..09` | 4929, 5461, 5310, 5677, 5633, 4551, 4605, 4711, 5031, 4897 |
| `anim-walk-noanimate-00..09` | 1210, 1604, 1110, 1091, 1169, 384, 650, 597, 727, 324 |

The previous P2 table is historical; these frames replace the walk PNGs. No hardware input or physical GPU validation; his doğrulanamadı.

| Local gate | Passed | Additional checks |
|---|---:|---|
| Baseline c117d0c | 442 | existing 10000-frame rotation test, Animate limits present |
| F3 | 444 | Xvfb drag / release and screen projection |
| P3 | 447 | preset and input regression tests |
| P4 | 451 | camera, lavapipe comparison and animation sequence |
| Optional ControlModule | 452 | deletion, camera, Humanoid movement and Restore; both GPU walk vectors identical to P4 |

P5 not ported. The default Players, Avatar, Humanoid, Movement and Input modules remain Luau and remain in defaults.toml. ControlModule can now be removed independently of CameraModule. No release or remote write.

## P5 — local port from 70d3b38

This supersedes the historical “P5 not ported” entry above. See CHARACTER.md for the new module boundary.

| Local gate | Passed | Additional checks |
|---|---:|---|
| P5a `0c4d713` | 79 targeted | `cargo test -p sentez-runtime -p sentez-luau --no-fail-fast`; standalone health, damage, state events, fixed motion, classic preset. |
| P5b `ab39b57` | 80 targeted | Same packages; stale respawn timer, spawn lifecycle, starter scripts and primitive rig. |
| P5c `056da3a` | 457 workspace | Full warnings-as-errors Clippy, `cargo test --workspace`: 0 failed, 1 ignored manual Studio profile. Includes 6 key_gate cases, Explorer, Stop, restore and action ordering. |
| Lavapipe, separately after each port | 1 per stage | `SENTEZ_REQUIRE_GPU=1 cargo test -p sentez-render --features gpu --test gpu_skinned animate_walk -- --nocapture`. Both vectors equal the P4 table above. No new PNGs required. |

Interim results are not added to these totals. Initial compilation overlapped source edits; an early doctest lost its rlib during a rebuild. The first C targeted run had one failed Animate restore assertion (81 passed); the complete rebuild passed it. Audit ceiling unchanged (1527). No change to .github, remote writes, CI or release. No physical GPU, keyboard or mouse verification: kod yazıldı, sayısal testle doğrulandı, his doğrulanamadı.

- varsayım: Önceki oturumun kimlik ve derleme talimatları bu oturumda bulunmadığından yerel `Sentez Local <sentez@localhost>` kimliği, micromamba Rust 1.100.1, iki iş, dev debug=0, incremental=0 kullanıldı. Depodaki ratchet korunur. 452 önceki turun bildirilen sayısıdır, bağımsız bir tam başlangıç koşusu değildir.
- varsayım: Restore Default Player Scripts on the player container resets the whole editable package, including Animate. Restore on the character container remains scoped. Older serialized ModuleScripts are not destructively removed.
- varsayım: `/mnt/user-data/outputs` is not writable and present_files is unavailable; provide the ZIP via the sandbox download page. Keep .git and the latest shoulder, marquee and walk captures. Omit 52 older tracked shots from the packaged working tree only; a sparse package can be expanded with `git sparse-checkout disable`. No runtime assets or Git objects are omitted.

### D — closing verification

`cargo clippy --workspace --all-targets -- -D warnings` passed; `cargo test --workspace`: 457 passed, 0 failed, 1 ignored (`bench::profile::studio_profile`). Formatting, naming, audit tokenizer and baseline checks passed. The physical feel, Windows release and publication are not tested.

# Veri kaybı denetimi

- varsayım: docs/AUDIT-PLAN.md ve docs/audit/mantik.md depoda ve erişilebilir eklerde bulunmadığından görev metni kapsam kabul edildi; belgeler yeniden üretilmedi.
- varsayım: 176218f ile 23fcadc arasındaki beş hedef dosyada fark olmadığından inceleme yolları geçerli.
- varsayım: Studio Kopyala ve Kes için aynı tamlık kontrolü uygulanır; Luau Instance:Clone davranışı değişmez. Hizmetler taşınabilir seçim dışındadır.
- varsayım: scripts/check-names.sh çalıştırılabilir işaretlenmediği için bash üzerinden çağrılır.
- varsayım: yer dosyası yükleyicisinin tüm uyarıları (atlanmış sınıf, özellik veya çözülemeyen başvuru) olası kayıptır. Kurtarma koruması aynı oturumda farklı bir dosyaya başarılı kayıttan sonra da özgün yolu korur. Yeni kopya yeniden açıldığında kendi yükleme sonucuna göre değerlendirilir.

# Denetim 4–7 (başlangıç fe25321)

- varsayım: A07 için görevdeki aşama 7 sırası geçerli; AUDIT-PLAN tablosundaki 11 yerine bu sıra izlendi.
- varsayım: taşınabilir olmayan hizmetler seçimden önce çıkarılır; kalan köklerin ilk seçim sırası korunur. Yinelenen anahtar kontrolü model içe aktarımına özgüdür; anahtarsız düğümler geçerlidir.
- varsayım: test verisi ve tanı iletileri ayar değildir; üretim kodunda sınıf ve özellik adları şemadan alınır. Denetim tavanları değiştirilmez.
- varsayım: orman dışı hedefler özgün kimliğe bağlı kalır. Duplicate arşivlenemeyen kökleri eskisi gibi atlar; Paste geçersiz hedefte bağlantıların panoya dönmesini önlemek için tüm grubu reddeder.
- varsayım: DataModel altı kökün kendisini içermez. Pano ve Undo nesneleri etiketlerini korur; görünürlüğü sorgu anındaki ata zinciri belirler.
- varsayım: otomatik karakter kaydırması yalnız Play modunda canlı LocalPlayer ile canlı Character modelini izler; Server ve Edit modlarında devre dışıdır.

varsayım: Aşama numaraları için AUDIT-PLAN yerine görevdeki 8–12 sırası ve bulgu kimlikleri esas alınır.
varsayım: A23 için izinli kökler tek Undo adımında uygulanır, reddedilenler değiştirilmez. Başarılar ve ret nedenleri nesne bazında Output’a yazılır. A22 ise bütünüyle atomiktir.
varsayım: Bozuk TOML veya UTF-8 içeriği ayrı bir yedeğe kopyalanır; yedek alınamazsa kayıt reddedilir. Sonlu olmayan veya pozitif olmayan snap alanları diğer ayarları silmeden yapılandırılmış varsayılana döner.

# G0 — G1'i kapat (başlangıç a5b0f5b)

- a5b0f5b CI (GET, yalnız okuma): audit işi başarılı, clippy adımı başarılı; `cargo test --workspace` bu oturumun başında sürüyordu, sonucu raporda ayrıca belirtilir.
- anim-walk lavapipe (Mesa 22.3.6 lvp, `SENTEZ_REQUIRE_GPU=1 cargo test -p sentez-render --features gpu --test gpu_skinned animate_walk`):

| Durum | anim-walk | anim-walk-noanimate |
|---|---|---|
| P4 tablosu (önceki tur) | 4929, 5461, 5310, 5677, 5633, 4551, 4605, 4711, 5031, 4897 | 1210, 1604, 1110, 1091, 1169, 384, 650, 597, 727, 324 |
| a5b0f5b, `visual_size = [6.38, 6.0, 1.213]` | 4929, 5461, 5310, 5677, 5634, 4550, 4609, 4713, 5033, 4899 | 1204, 1592, 1107, 1096, 1134, 402, 643, 601, 753, 319 |
| fe36872 (a5b0f5b'nin atası, aynı sürücü) | P4 ile aynı | P4 ile aynı |
| bu tur, `visual_size` varlığın tam ölçüsü `[6.379734, 6.0, 1.2126485]` | P4 ile aynı | P4 ile aynı |

Sapmanın nedeni: `visual_size` üç ondalığa yuvarlanmıştı. Veri tam bind ölçüsüne getirilince iki dizi de P4 sayılarıyla birebir aynı. Gerçek GPU, klavye ve his doğrulanamadı.

- varsayım: MeshPart `Material` ve `TextureID` iskinli yolda çizilmez: köşe renkleri varlıktan gelir, doku koordinatı yok, malzeme tablosu (`gpu/material_table.rs`) iskinli boru hattına bağlı değil. Bağlamak yeni bir iskinli malzeme yolu gerektirir; bu turda yapılmadı. Bunun yerine `player.toml` `ignored_properties` listesindeki özellikler düzenlendiğinde Output'a uyarı yazılır (`ignored_notice`). Test: `texture_edit_on_the_skinned_mesh_is_reported_and_a_plain_part_is_not`. Scriptten yazılan değer için bildirim yok (yalnız Studio Properties yolu).

# G2–G8 oturumu (başlangıç 9e4864e, CI yeşil: GET ile okundu)

## G2 — A16 Luau yürütme bütçesi

- Sınırlar `data/config/luau_budget.toml`: dilim başına süre (`time_limit_ms`), VM başına bellek (`memory_limit_mib`), saat okuma aralığı ve ileti şablonları. Rust yalnız yorumlar; sıfır değer ve boş yer tutucu yükleme hatasıdır.
- Süre: `sentez-luau/src/budget.rs` VM kesmesinde (Luau interrupt) son tarihi kontrol eder. Dilim = ana bilgisayardan her giriş (betik başlatma, `step`, giriş/viewport olayı, komut çubuğu). İç içe girişler tek son tarihi paylaşır. Süre dolunca aynı dilimde sonraki her kesme hata verir, bu yüzden `pcall` döngüyü kurtaramaz.
- Bellek: `Lua::set_memory_limit`. Kanıt: `tests/budget.rs` (24 MiB sınırı, tablo büyütme ve dizgi katlama "not enough memory" ile durur, tepe kullanım sınırı aşmaz, kesilen VM sonra çalışır).
- Kesilen VM güvenilmez sayılır: Studio `discard_cut_vm` Play'i durdurur (sahne anlık görüntüden döner), sonraki Play yeni VM kurar (`_G` sızıntısı, zaman ve görevler temiz; Studio ve luau testleri).
- varsayım: varsayılanlar 500 ms ve 256 MiB; ölçüme dayalı ayar değil, makul başlangıç. Gerçek bir oyunda çok kare süren işler görülürse `luau_budget.toml` değiştirilir.
- Sınır: yalnız Luau bayt kodu çalışırken kesilir. Rust tarafındaki uzun çağrılar (fizik adımı, tek bir çok büyük C işlevi) kesilmez; bellek sınırı yalnız Luau ayırıcısını kapsar, Rust tarafı (DataModel) kapsam dışıdır. `pcall` ile yutulan bellek hatası Studio'da abort bayrağı kaldırmaz (hata Output'ta yine görünür).
- Kapsam dışı: bağımsız Player kesilen VM'yi şimdilik atmaz (`take_abort` G7'de ortak adaptörle bağlanacak). 

## G3 — A18 + A21

- A18: `run_scripts` artık `StartReport` döner (bulunan, başlatılan, hatasız çalışan, hatalı; hatalıların adı ve aşaması: derleme / başlatma / ilk dilimde çalışma). `run_source` davranışı değişmedi (çalışma hatası loglanır, `Ok`); `create_thread` hatası artık Output'a yazılır. Metinler `data/config/diagnostics.toml`. "Hatasız çalışan" = ilk dilim (ilk `task.wait`a ya da sona kadar) hatasız; sonraki karelerde çıkan hatalar sayılmaz.
- A21: giriş, imleç, viewport ve DOM olay köprüsü hataları `Shared::report_bridge` ile Output'a bağlamıyla (köprü adı, tuş/olay ayrıntısı, ileti) yazılır. Aynı köprü + aynı ileti ilk seferde yazılır, sonra yalnız `repeat_log_every` (300) tekrarda sayıyla. Studio `eprintln!` kaldırıldı.
- varsayım: tekrar anahtarı (köprü, ileti); ayrıntı yalnız ilk görülen örnekte gösterilir, böylece her tuş için ayrı satır çıkmaz.
- Sınır: DOM olay köprüsünün dönüşüm hatası (`instance_to_lua`) tetiklenebilir bir girdiyle üretilemedi; o yol birim testle (`report_bridge_error`, Events) doğrulandı, uçtan uca tetiklenmedi.
- Studio'da `play_input.rs` hatayı artık kendisi yazmaz; `LuauRuntime::input/viewport/cursor` yazar ve `Err` döndürmeye devam eder.

# G4–G8 oturumu (başlangıç 648cfb4, CI yeşil: GET ile okundu)

## G4 — A17, A24, A25 (tamamlandı)

- A17: `starters::ensure/populate/insert` artık gerçekten oluşturulan betikleri (`Added { id, name }`) döndürür. `LuauRuntime::defaults_lines` iki ayrı Output satırı üretir: bu oturum için eklenenler ve konteyner doluyken eklenmeyen (silinmiş) olanlar. Eski "yerleşik kopyalar kullanılır" iddiası kalktı. Metinler `data/config/diagnostics.toml` `[defaults]`. Testler: `runtime/tests/starters.rs` (boş, kısmi, konteyneri olmayan, tam), Studio `legacy_place_play_suggests_inserting_default_scripts`.
- A24: Config yüklenemezse Animate hatayı `script:GetFullName()` önekiyle bir kez fırlatır; Animate silinmişse betik çalışmadığı için hata yoktur. `docs/ANIMATION.md` güncellendi. Test: `broken_animate_config_errors_once_with_context_and_deleted_animate_is_silent`.
- A25: `Defaults::load` modül adı/dosya tekrarını, kaynağı olmayan girişi, kullanılmayan kaynağı ve boş kaynağı reddeder; boş metne düşme yolu kalktı. Testler `sentez-dom/src/starters.rs`.
- varsayım: Animate hatası uyarı değil hata olarak yazılır; denetim betiği Luau içine yeni metin sabiti koymayı yasakladığı için ileti motor tarafından değil hata değerinden gelir.

## G5 — A19, A20 (tamamlandı)

- A19: `run_module` dönüş değerlerini sayar; 0, `nil` ve 2+ değer reddedilir, `false` ve tek değer kabul edilir, hatalı sonuç önbelleğe girmez, özyineleme hatası korunur. Test: `module_return_count_is_checked_and_failures_are_not_cached`.
- A20: `DomEvent::ChildAdded/ChildRemoved` değişim anındaki ata zincirini (`ancestors`) taşır; `pump_dom_events` zinciri yeniden hesaplamaz. Testler: `child_events_record_the_ancestor_chain_of_the_moment` (dom), `descendant_events_use_the_ancestors_of_the_moment_of_change` (luau).

## G6 — A26, A27 (tamamlandı, sınırlarla)

- A26: `Rig::parse/validate` (benzersiz ve boş olmayan ad, ebeveyn daha önce listelenmiş: eksik ebeveyn, döngü, çift ad). `mannequin_with` bozuk rigde `DomError::Rig` döner ve hiçbir nesne oluşturmaz. Render tarafı `build(rig, bytes)` Result döner (yanlış skin, olmayan kemik, bozuk bayt); `ASSET` Result tutar, `extract` hata durumunda çizmez, `character_asset_status` hatayı verir, `character_natural_size` artık `Option`.
- Sınır: çevrimdışı klip dışa aktarımı (`clip_export::load`) gömülü varlık bozuksa hâlâ panic eder; çalışma zamanı yolu panic etmez.
- A27: `HasAppearanceLoaded` karakter atanınca değil, refill ve betikler bitince (`CharacterAppearanceLoaded`ten hemen önce) true olur; `CharacterAdded` içinde false. Mid-load hatada false kalır, olay ateşlenmez. `leave` durumu temizler. Testler (`runtime/tests/character.rs`): ilk yükleme, `LoadCharacter` ve ölümle yeniden doğuş, StarterGui betiğinde derleme hatası, Stop sonrası temiz sahne ve yeni VM.

## TAMAMLANMADI: G7 (A10) — bağımsız Player ve Studio Play aynı giriş adaptörünü kullansın

Başlanmadı (oturum çağrı limiti). Plan: `viewport/play_input.rs` ve `key_gate.rs` Studio'dan `sentez-runtime` altında `egui` özelliğiyle kapılı bir modüle taşınır; `camera_sync::game_camera/apply_cframe` da oraya. `sentez-player` `Player::update` serbest kamerayı bırakır, `play_input::update` ve `game_camera` kullanır; `Game::tick` sonrası `runtime.take_abort()` ile kesilen VM'de oyunu bitirir (G2 notu). Test: aynı kayıtlı egui girdisiyle iki istemcinin Character konumu, CurrentCamera ve blur sonrası tuş durumu.

## TAMAMLANMADI: G8 (A30, A31, A32)

Başlanmadı. A30: AGENTS.md "Tune character movement feel" satırı `data/gameplay/movement.luau` diyor, dosya yok; gerçek yol `crates/sentez-luau/src/gameplay/motion.rs` ve `data/characters/default/movement.toml`. A31: `scripts/audit-data.py` yalnız dosya başına sayı karşılaştırıyor; ihlal kimliği (dosya, değer, tür) çoklu kümesi karşılaştırılmalı. A32: `studio_settings.rs show` arama `contains` kullanıyor; terimler sözcüklere bölünüp sıradan bağımsız eşleşmeli.

## Doğrulama durumu

Geçti: `check-names.sh`, `test-audit.py`, `audit-data.py --check`, `cargo fmt --all -- --check`, sentez-dom, sentez-luau (diagnostics, runtime, budget, animation), `sentez-render --lib character`, sentez-runtime (`starters`, `character`), sentez-studio (`session` filtreli 15 test). Çalıştırılmadı: tam `cargo clippy`, tam `cargo test --workspace`, GPU testleri.

# G7–G8 oturumu (başlangıç aedbaec, CI yeşil: GET ile okundu)

- A30: AGENTS.md hareket tarifi `crates/sentez-luau/src/gameplay/motion.rs` ve `data/characters/default/movement.toml`'a bağlandı; `data/templates/x.toml` yer tutucusu `<name>` oldu. `scripts/test-audit.py` AGENTS.md'deki depo köklü yolların varlığını sınar.
- A31: baseline artık dosya başına `kind: value` çoklu kümesi (`[violations]`); eşit sayılı takas hem "NEW" hem "stale" verir, salt satır taşıması kabul edilir. Dosya taşıması (örn. G7 taşıması) da takas sayılır, baseline `--update-baseline` ile yenilenir.
- A32: arama terimleri `data/config/settings.toml` `[search]` içinde (Türkçe eşanlamlılar dahil); sorgu küçük harfe çevrilip sözcüklere bölünür, her sözcük bölümün bir teriminde geçmeli, sıra önemsiz. Birleşik noktalı `İ` küçük harfte `i` olur.
- G7 (A10): `play::{input, key_gate, camera}` `sentez-runtime` altında `egui` özelliğiyle; Studio ve `sentez-player` aynı modülleri kullanır. `Player::frame` serbest kamerayı bıraktı, `Game::tick` sonrası `take_abort()` ile kesilen VM'de `shutdown` + pencere kapatma. Test: `viewport::parity_tests` aynı kayıtlı egui girdisini Player ve Studio `Viewport::show` ile oynatır; her karede Character konumu, CurrentCamera, W/Space durumu (blur sonrası dahil) ve çizim kamerası eşit.
- Sınır: Player'da `look` yalnız sağ tuş sürüklemesinden gelir; Studio'nun imleç kilidi (`lock_center/current`) ve Shift-lock yolu Player'da yok, bu yüzden kayıtlı girdide sağ tuş sürüklemesi/kilit yok.
- Clip dışa aktarım: `clip_export::export_all` ve `rest_relative_local` bozuk gömülü varlıkta `Err` döner (panic yok); test kırpılmış ve boş baytla.
- Doğrulama: `cargo test --workspace` 45 paket, 551 test geçti, 0 başarısız; `cargo clippy --workspace --all-targets -D warnings` temiz; GPU testleri (`required-features`) çalıştırılmadı.

# G2 kapanış notu (e9b5386..2c0edd1)

- 4d1d8b3: Player'da giriş işleyicisi VM'yi keserse oyun aynı karede biter (`end_if_cut` giriş sonrası da çağrılır), imleç bırakılır, biten oyun ikinci kez kapanmaz.
- 2f43133: Studio `tick` kesilen VM'yi Play onu yeniden adımlamadan önce atar (`discard_cut_vm`); `start` betikler sonrası da atar.
- 5a7fa51: `pcall`/`xpcall`/`settle` hata değerini `native.fault`a verir; bellek sınırı hata metni (`luau_budget.toml` `memory_error`) bellek kesmesi sayılır, betik yutsa da Play biter.
- 2c0edd1: bu davranışın Player ve Studio testleri.
- 6a68977 (A32): arama sorgusu ve terimlerde noktalı/noktasız i katlanır.
- Doğrulama (bu oturumda çalıştırıldı, geçti): `sentez-luau --test budget` 10/10, `sentez-player --lib` 4/4, `sentez-studio --bins` filtreli (`session`, `viewport::parity`, `play`) 29/29.
- Çalıştırılmadı: tam `cargo test --workspace`, clippy, GPU testleri. GitHub Actions durumu belirteçle okunamadı (check-runs 403); `actions/runs` 2c0edd1 için `in_progress` gösterdi, sonuç bilinmiyor.

# İkinci mantık denetimi oturumu (başlangıç 2c0edd1)

- Bulgular `docs/audit/mantik-2.md`: B01 (NaN/inf kaydı dosyayı okunamaz yapıyor), B02 (Exit sormuyor), B03 (geri al kardeş sırasını bozuyor), B04 (62+ derinlik okunamıyor). Dördü de düzeltildi ve testli; Play→Stop tam dönüşü hata çıkmadı, regresyon testi eklendi.
- TAMAMLANMADI: şüpheler (pencere X elle, `pack::read_payload` taşma, geri alınan özelliğin açık varsayılanı, servis düğümlü model içe aktarma) testle üretilmedi, düzeltilmedi. Tam workspace testi ve CI sonucu doğrulanmadı.

# Fizik sorgusu oturumu (başlangıç d315217)

- Görev 1: `PhysicsWorld::sync` DataModel revision ve grup sürümü değişmediyse hiçbir şey yapmaz; kendi yazdığı (weld hizalama, düşen Part silme) sonrası bir kez daha çalışır. Sorgudan hemen önce taşınan Part'ın collider konumu artık sorguya yansıyor (önceden adım atılmadan yansımıyordu). Ölçüm ve testler `crates/sentez-physics/tests/query_{perf,sync}.rs`, `crates/sentez-luau/tests/physics_query_sync.rs`.
- Görev 2: 13 crate için clippy `-D warnings` ve `cargo test -p` temiz (studio 263 geçti, 2 ignored); GPU testleri çalıştırılmadı. `mantik-2.md` Şüpheler tablosu B05/B06/B07 kapalı, B02 pencere X ve B07 arayüz yolu açık; B08 eklendi.

# Fizik ve 10 bin Part ölçüm oturumu (başlangıç b8a3e21)

- Görev 1: `query_perf.rs` Part taşınan durumla genişletildi; sayılar `docs/PERF.md`de. Değişmeyen modelde sorgu 3228 ms → 0.05 ms (100 sorgu); her sorgudan önce bir Part taşınırsa hâlâ tam tarama var (~35 ms/sorgu), kazanç yok.
- Görev 2: `bench/scale.rs` ignored testleri (kaydet, yükle, geri al/yinele, Play başlat/durdur/tick, fizik adımı, Luau adımı, Explorer) 10 bin Part ile çalıştı, boyut küçültülmedi; sayılar PERF.md'de. En yavaş: Play karesi 106-137 ms, kaydet 124 ms, Play başlat 131 ms. GPU/çizim ölçülmedi.
- Düzeltme: b30cbed'in denetim betiği (10_000 literali) ve fmt kontrolü başarısızdı ama itildi; bir sonraki commit düzeltir.
- Görev 3a: `PhysicsWorld::sync` yalnız özelliği değişen Part'ları okur (`DataModel::property_changes_since` günlüğü). Taşınan Part'lı 100 sorgu 3587 → 174 ms, Play karesi 137 → 22 ms ve 106 → 23 ms (3 çalıştırma ortancası, GPU yok). Yapısal değişiklik, eklem, günlük taşması, başka model → tam tarama; testler `sync_incremental.rs`, dom günlük testleri.

# CI onarım oturumu (başlangıç c132d33)

- c132d33 CI'da `sentez-studio` testi `a_memory_error_swallowed_by_pcall_still_ends_play` düştü (günlük API'den okundu); fizik günlüğü değişikliğiyle ilgisizdi. Neden: test gönderilen bütçeyle (256 MiB bellek, 500 ms süre) çalışıyordu; yavaş/yüklü koşucuda süre sınırı önce doluyor, Output'ta bellek yerine "time limit" mesajı çıkıyordu. Tek çekirdeğe sabitlenmiş ve 7-11 boş döngülü yükte yerelde üretildi, düzeltmeden sonra aynı yükte geçti. Düzeltme 002897e: test bellek 24 MiB, süre 120 kat bütçeyle çalışır (`EditorSession::play_budget`); beklenti aynı.
- Artımlı eşitleme denetimi: `sync_changed_parts` değişen Part'ları uygulayıp sonra eklem görünce tam taramaya düşüyordu; tarama o Part'ları "değişmemiş" görüp sorgu dizinini güncellemiyordu (taşınan Part sorguda eski yerinde). Düzeltme f5d2cc7: önce vazgeçme kararı, sonra uygulama. Testler: `sync_random.rs` (40 tohum x 90 işlem: taşı, boyutla, bayrak, ekle, sil, yok et, ebeveyn değiştir, eklem ekle/aç-kapa/kaldır, öznitelik, geri al/yinele; tam tarama ile karşılaştırır; eski kodda seed 10'da düşer; 1500 tohum bir kez çalıştırıldı, geçti), `sync_incremental.rs` yeni regresyon testi.
- CI f5d2cc7: GET ile okundu, success.

# Her karede Part üreten senaryo oturumu (başlangıç 47c2fe9)

- 47c2fe9 CI success. `scale_spawn_each_frame` fafe3b4 ve 47c2fe9'da çalıştırıldı: artımlı fizik eşitlemesi bu senaryoda fark yaratmadı (kare 8.94 / 8.70 ms, sahne 14.47 / 13.48 ms; ölçüm `docs/PERF.md`de).
- Düzeltme 0c42390: `sentez_render::Extractor` + `SceneCache` yalnız günlükte adı geçen Part'ları yeniden çıkarır ve anahtarını yeniden hesaplar. Sahne yenileme 15.15 → 4.47 ms (3 tur ortanca). Test: `scene::tests` (20 tohum, tam çıkarma ile karşılaştırır), `scene_update` anahtar testi.
- TAMAMLANMADI: ikinci aşama (tick ~9 ms). Süre rapier adımında (240 Hz, karede 4 alt adım, ~4.3 ms) ve uzamsal dizin yeniden kurulumunda (~0.8 ms); rapier içi profil çıkarılmadı, kod değişmedi. Sahne yenilemenin kalan ~4.4 ms'si: kayıt kopyaları ~2.3 ms, görünür karakter ~1.6 ms.
- Çalıştırılmadı: tam `cargo test --workspace`, GPU testleri. Yalnız `sentez-render` ve `sentez-studio` clippy `-D warnings`, `scene` testleri ve `character_object` testi çalıştı.

## Cleanup turn: data extraction and file split

TAMAMLANMADI: hard-coded value audit went from 1523 to 1253 violations (target 0). Remaining by area:
sentez-studio 683, sentez-render 219, sentez-luau 161, sentez-physics 45, sentez-import 41, sentez-project 29,
sentez-reflection 21, sentez-types 20, sentez-dom 15, sentez-cli 8, sentez-player 8, sentez-runtime 2, data 1.
By kind: numeric 844, user-visible text 283, instance/animation/service name 69, path/asset name 53, name/key string 4.

Done:
* `script_editor/{popup,mod,view}.rs` metrics and strings -> `data/config/script_editor.toml`, `data/config/ui_text.toml`
  (typed in `sentez-studio/src/config/{script_editor,ui_text}.rs`, loaded once through `embedded_toml!`).
* `gpu/texture_pack.rs` size and neutral layer -> `data/config/textures.toml` (`TEXTURE_SIZE` const became `texture_size()`).
* `gpu/globals.rs` sky model -> `[atmosphere]` in `data/config/render_quality.toml`.
* `mesh.rs` block/wedge topology -> `data/config/unit_meshes.toml`.
* Allowlist rules added with reasons: pixel codec (`texture_codec.rs`), channel counts, std140 uniform layout, RGB/RGBA arrays.
* Split into modules (move only): datamodel, session, tree_ops, world, script_editor/buffer, runtime, place; texture codec out of texture_pack.

Next, in this order:
1. `sentez-studio`: `panels/properties/components.rs` (27; labels need a `&'static [&'static str]` -> data-backed return type),
   `bench/scene.rs` (23), `snapshot/raster.rs` (22), `viewport/outline.rs` (21), `ui/widgets/snap.rs` (21),
   `panels/assets/browser.rs` (21), `panels/assets/mod.rs` (19), `config/theme.rs` (19), `bench/mod.rs` (19),
   `template_picker/home.rs` (17), `panels/properties/editors.rs` (17), then the rest of the user-visible text into `ui_text.toml`.
2. `sentez-render`: `gpu/geometry.rs` (28), `gpu/sky_images.rs` (20), `gpu/instances.rs` (17), `gpu/resources.rs` (14), `gpu/renderer.rs` (13).
3. `sentez-luau`: `datatypes/cframe.rs` (34) and `datatypes/physics.rs` (25) are Roblox member names; they should come from
   generated `sentez_types::names` constants (see AGENTS.md) rather than data files. `api/http_service.rs` (19).
4. `sentez-physics/src/joints.rs` (29), `sentez-import/src/obj_importer.rs` (15), `sentez-project/src/pack.rs` (14).

Not verified: GPU tests (`--features gpu`, need an adapter) were only compiled and linted, not run; the full workspace test
run is left to CI. Tests run locally: sentez-dom, sentez-physics, sentez-project, sentez-luau, sentez-studio (after the split),
sentez-render default tests (after the data moves).

# Sınıf sistemi ve gömülü değer oturumu (başlangıç 96a96a0)

- Sınıf sistemi bitti: 299 sınıf / 3242 üye / 271 enum kodda (`sentez-reflection/src/classes/`), JSON şema ve dönüştürücü silindi. Taşınacak sınıf kalmadı. Her grup silinmeden önce geçici testle eski JSON ile (tip, varsayılan, etiket, güvenlik, kaydedilme) karşılaştırıldı.
- Desteklenmeyen sınıf/özellik `Instance::preserved` ile korunup geri yazılır (`sentez-project/tests/unsupported.rs`). Studio böyle bir dosyada kurtarma uyarısı verir ve kaynağın üstüne yazmaz; kayıpsız içerik için bunun gevşetilip gevşetilmeyeceği açık bir karar.
- TAMAMLANMADI: gömülü değer denetimi 1253 -> 886 (hedef 0). Kalanlar:

```
violations: 886  allowlist rules: 11  allowed hits: 3333  files: 361
by category: {'numeric literal': 849, 'path/asset name': 24, 'user-visible text': 8, 'name/key string': 4, 'instance/animation/service name': 1}
by area: {'sentez-studio': 470, 'sentez-render': 209, 'sentez-luau': 74, 'sentez-physics': 43, 'sentez-import': 33, 'sentez-project': 24, 'sentez-types': 15, 'sentez-player': 6, 'sentez-cli': 5, 'sentez-reflection': 5, 'sentez-runtime': 1, 'data': 1}
```

- Kalan sayısal değerler anlamlı alanlarla `data/**`e taşınmalı; sıra: studio, render, luau. Kalan dizeler çoğunlukla `const` dizileri (shaders.rs, sky_images.rs, shortcuts.rs) ve desen eşleşmeleri.
- Doğrulanmadı: GPU testleri (çalıştırılmadı), pencereli arayüz elle denenmedi, gerçek kullanıcıların eski dosyaları (yalnız testler ve `examples/`).

## 60fe73e sonrası — 59dc44c tabanı

Git geçmişi ve farkında Studio ayarlarının veriye taşınması, Play dönüşü ve giriş temizliği, kurtarma kopyaları, Home kitaplığı, yüzey dokuları ve ortak G1 yerleşimi öne çıkıyor. Linux başlangıcında `bash scripts/check.sh` ad ve veri denetimlerini geçti (412/412), altı dosyada rustfmt farkıyla durdu (çıkış 1). Bu koşuda Clippy, testler ve parity çalıştırılmadı. Biçim farkları ayrı commit ile giderildi. Windows açık.

## Home, yüzeyler ve G2

- egui-wgpu 0.29.1 içinde `winit.rs` dokuları komut gönderiminden önce bırakıyor. Home oluşturma ve açma testlerinde çizilen kimlik aynı karede serbest kaldı. Studio çizdiği dokuları sonraki kareye kadar tutuyor. Tüm şablonlar ve kayıtlı proje kitaplığı başsız testte geçti. Gerçek Windows çökmesi doğrulanmadı.
- textures dalından 0bab560 alındı. Koyu yüzeyde soluk beyaz decal için sRGB karşılaştırması geçti.
- G2 varsayımı birincil fare düğmesiyle sınırlı. Active ve Interactable olan en üst TextButton basışı alır. Studio ve Player sayaç testi, Luau olayları, kırpma, iptal, kamera ve dünya yönlendirme testleri geçti.
- Linux x86_64, Rust 1.101.0, Mesa 26.1.6 Lavapipe ile `CARGO_NET_OFFLINE=true SENTEZ_REQUIRE_GPU=1 bash scripts/check.sh` çıkış 0. 655 geçti, 8 atlandı. Veri denetimi 412/412. Mesa 25 üzerinde beş grafik testi başarısız oldu. MSAA ve saydamlık hataları 59dc44c üzerinde de tekrarlandı.
- TAMAMLANMADI: Windows CI ve gerçek pencere/fiziksel GPU açık. Home'da her şablonu oluştur, kaydet, kitaplıktan ve Dosya menüsünden aç. Varlık önizlemesi açıkken proje değiştir. Studio ve Player'da examples/button-counter/game.snplace ile tek tıklama, dışarı bırakma, odak kaybı ve ikinci Play'i dene.

## 2063c8f sonrası — viewport ve G3

Başlangıçta ve son durumda Linux'ta `bash scripts/check.sh` geçti. Son koşuda 663 geçti, 8 atlandı, veri denetimi 412/412. Mesa 26.1.6 Lavapipe kullanıldı. Önceki 2063c8f Windows CI koşusu geçti.

- F, Explorer'dan seçilen parçaların ve alt parçaların köşelerini kadraja alır. Sağ tuş bakış, orta tuş kaydırma, Shift hızlandırmadır. Tekerlek, imlecin altındaki yakın yüzeye yaklaşırken hareketi sınırlar.
- Mavi çizgi yönlendirilmiş kutunun dış sınırını izler. Obby Start üzerinde aynı kamera ve 1100×720 başsız görüntülerde gizmo konturu karşılaştırıldı. Donanımda dinamik çözünürlük hareket oranı %85, durulma süresi 150 ms oldu. Yazılımsal sürücü oranı değişmedi.
- G3 tek öğeyle sınırlı. Sayaç örneğinin başsız görüntüsünde seçim, Explorer ve Properties eşleşti. Taşıma, köşeden boyutlandırma, iptal, Undo ve Redo egui olaylarıyla sınandı.
- TAMAMLANMADI: Bu değişikliklerin Windows CI sonucu, gerçek pencere ve fiziksel GPU'da giriş hissi, panel eşleşmesi ile FPS doğrulaması açık. A1 görsel çözümleme, D1 parkur kabul senaryosu ve G4 sonraki işler.

## cd94026 sonrası — gizmo, görüntüleme ve karakter

Başlangıçta Linux üzerinde `bash scripts/check.sh` geçti. 663 test geçti, 8 test atlandı. Rustudio 560adf00 sürümünün masaüstü varsayılanları referans alındı. Görünüş ve davranış Sentez içinde bağımsız uygulandı.

- Move okları pivotun 34 piksel uzağından başlıyor. Çizgi 6 piksel, uç 24 piksel, koyu kontur kaldırıldı. Çakışan tutamaçlarda doğrudan isabet edilen öndeki tutamaç öncelikli. Obby Start, 1100×720, aynı kamera ile [önce](../shots/move-handles-before.png) ve [sonra](../shots/move-handles.png).
- Gökyüzü dönüşü testinde değişen zemin pikseli sayısı başlangıçta sıfırdı. [Yeni görüntüde](../shots/sky-reflection.png) yansıma gökyüzünü izliyor. Yerel nesne yansıması kapsam dışında. Player wgpu varsa Studio ile aynı 3B çiziciyi kullanıyor. Pencere boyutu değişince doku kimliğini koruyor.
- Özel bir ModuleScript hem StarterPlayerScripts hem PlayerScripts içinde iki özel tablo alıyordu. Yeni testte ikisi de sıfır argüman alıyor. Yalnızca gömülü başlatıcı özel tablolara erişiyor. Önceki varsayılan modüller çalıştırılırken ad, uzunluk ve CRC32 ile tanınıyor. Özel olarak değiştirilmiş eski betikler elle uyarlama gerektirebilir.
- Yeni Animate, Animator üzerinden ağırlıklı klipleri oynatıyor. Oyun sırasında AnimationId değişimi, oturma ve bekleme klibinin değiştirilmesi ve varsayılana dönüş test edildi. Kayıtlı Animate betiği kendiliğinden değişmez.
- TAMAMLANMADI: Windows CI sonucu, fiziksel GPU ve gerçek pencere açık. Move oklarını farklı açılarda sürükle. Studio ve Player'da aynı sahneyi açıp gölgeyi, metal yüzeyi ve pencere boyutunu karşılaştır. Play, Stop ve tekrar Play ile yürüme, atlama, kamera ve yeniden doğmayı dene. Rustudio ile birebir görsel eşleşme, araç animasyonları ve PlayEmote doğrulanmadı.

Son kontrol b594aca üzerinde Linux ve Mesa 26.1.6 Lavapipe ile `CARGO_NET_OFFLINE=true SENTEZ_REQUIRE_GPU=1 bash scripts/check.sh` çıkış 0 verdi. 669 test geçti, 8 atlandı, 0 başarısız. Veri denetimi 412/412. [Windows CI](https://github.com/sentezistan/engine/actions/runs/51865231508) arka planda başlatıldı.

## 319039f sonrası — Ctrl, viewport hissi, seçim

- 319039f Windows CI success. Ctrl basılıyken Play/Player'da WASD ve zıplama çalışır (Alt/Mac Cmd hâlâ keser); Play sırasında Ctrl+WASD Studio kısayollarını tetiklemez. Test: `ctrl_held_still_delivers_movement_and_jump`.
- Rustudio'da F, bakış, kaydırma, tekerlek ve uçuş yumuşatmasız; bizde de kaldırıldı. Bakış 0.25°/px. Tekerleğin yüzeyde durma sınırı korundu.
- Görünmez (Transparency=1) seçili parça konturunu ve gizmosunu korur. Yok edilen parça seçimden düşer, Stop sonrası geri gelir. Rotate sürüklemede açı dilimi, adım çizgileri, "°" etiketi; Shift adımı kapatır.
- runtime/studio/player/dom testleri ve clippy yerelde geçti; gerçek pencerede denenmedi.

## 4c0039b sonrası — Windows CI ve karakter kontrolleri

- Başlangıçta Rust kurulu değildi. Kurulumdan sonra Linux'ta ilk tam kontrol Player testinde durdu (GL, vertex storage buffer sınırı 0). Windows CI #75 hatası ayrı olarak Linux'ta da üretildi. `invisible_parts_keep_their_outline` üç yerine iki parça buluyordu.
- 786fb89 ile Workspace seçim sınırları gizmo ile aynı dönüşümlerden hesaplanıyor. Tam saydam parça çizim ve fareyle seçim listesine girmiyor. Rustudio 1c0e264 kaynaklarında `walk_selected_parts` ve `draw_selection_outline` incelendi.
- 1edeff1 ile ControlModule'da üç hata önce testle üretildi, sonra düzeltildi. Ayrıntılar CHARACTER.md içinde. Varsayımımız mevcut kullanıcı betiklerini değiştirmeden varsayılan kaynağı düzeltmek. Önceden kaydedilmiş kaynaklar otomatik yenilenmedi.
- Linux x86_64, Rust 1.101.0, Mesa 22.3.6 Lavapipe ile SENTEZ_REQUIRE_GPU=1 bash scripts/check.sh geçti (678 başarılı, 8 atlanan, denetim bütçesi 400). Ayrı testlerde viewport 26/26, character 25/25 ve gpu_render 12/12 geçti. Mesa 25.0.7 ile MSAA ve saydamlık testleri başarısız oldu. SwiftShader gökyüzü testinde takıldı. Windows'ta yeni sürüm ve gerçek pencere doğrulanmadı.
- Sınıf kaynağı crates/sentez-reflection/src/classes. Etiket ve üst nesne kurallarına göre 299 tanımdan 171'i eklenebilir. parity bunların 37'sinde en az bir eksik sınıf metodu gösterdi. Özellik, olay ve görsel davranış kapsamı ölçülmedi.
- TAMAMLANMADI: 1a'nın kalan modül ve çağrı yollarının ayrıntılı hata taraması. 1b–e için özel başlangıç kancalarının kaldırılması, Roblox modül hiyerarşisi, hareket, kamera, animasyon ve yeniden doğma kapsamı. 2–8 için viewport ve ViewCube, betik editörü, Explorer menüsü, Output, üst bar ve görüntüler, CFrame ve isteğe bağlı grafik turu. Sırayı korumak için bu işlere geçilmedi.

## StarterCharacter ve isteğe bağlı başlangıç betikleri

- PR #2 ve #3 Windows denetimlerinden sonra main ile birleşti. #2 sonrası main üzerinde 10 bin parça performans testi süre sınırını aştı. Yeniden çalıştırma iptal edildi. Eşik değiştirilmedi.
- Yeni proje şablonlarında StarterPlayer.StarterCharacter düzenlenebilir. Play ve LoadCharacter kopya kullanır. Geçersiz kopya önceki karakteri yok etmez. Model silinirse oyuncu oluşur, Character boş kalabilir veya kullanıcı betiği tarafından atanabilir.
- Yeni projelerde başlangıç içeriğinin eklendiği dosyada saklanır. Boş klasörler, boş modül kaynakları, özel LocalScript ve yeniden doğma test edildi. İşaretsiz eski projeler geçici uyumluluk davranışını korur. Açıkça seçilen primitive rig seçeneği korundu.
- TAMAMLANMADI: Eski işaretsiz projelerde geçmiş silme niyetini belirleme, gerçek pencerede elle doğrulama, 1a kalan hata taraması, 1b–e ve 2–8. Özel bootstrap hâlâ mevcut.

## PR #4 son devir
- PlayerScriptsLoader, bağımsız Config, seçili klasöre sınırlı Restore ve kalıcı PlayerGui düzeltmeleri yapıldı. 32 karakter ve 17 başlangıç testi geçti. Son tam Linux kontrolü kamerasız eski dosyada captured_press_blocks_camera_motion testinde durdu. Düzeltmeden sonra bu test geçti.
- TAMAMLANMADI: Son kamera düzeltmesi sonrası tam scripts/check.sh, Windows sonucu, gerçek pencere ve docs/DEVIR.md içindeki kalan işler. Önce PR #4 başını doğrula.

# Kapanış, logo ve ilke turu (başlangıç 96bb580)

## 0 ve 0c
- main CI (52b4b4b) yeşildi. 10 bin Part testi: tek düşen koşu b8e520a, Windows "Microsoft Basic Render Driver", 6661 ms (sınır 5000). Ölçüm (lavapipe, 1280x720, sonraki kare): Low 1 Part 82 ms / 10k 132 ms; High 1 Part 130 ms / 10k 504 ms; Medium 10k 464 ms, msaa=1 ile 312, shadow_filter=0 ile 403, ao_samples=0 ile 458. Maliyet Part sayısından değil yazılım rasterizer'da piksel gölgelemeden (en çok 4x MSAA). Öne-arkaya sıralama denendi, fark yok, alınmadı. Eşik ve test değişmedi; yavaş Windows runner'da yine düşebilir.
- Logo: `data/brand/brand.toml`; PNG/ICO `tools/gen_icons.mjs` ile (librsvg mask'ı doğru çiziyor, görüntüyle bakıldı). Pencere ikonu, Windows .exe kaynağı (bağımlılıksız .res), üst bar, açılış ekranı. `sentez build ... [ikon.png|jpg]` player içindeki ikon baytlarını yerinde değiştirir. Gerçek Windows'ta görev çubuğu/Explorer ikonu denenmedi.

## 1a küçük ilke ihlalleri
- IL-02, IL-03, IL-11, IL-12, IL-08 düzeltildi (ayrı commitler). IL-12 ile kamera varsayılanı da `orbital_classic` oldu; omuz kamerası `CameraPreset` attribute'u ile seçiliyor. Eski kayıtlı CameraModule yalnız kök parçayı soldurduğu için kemikli mesh'i artık soldurmaz (kaynak değiştirilmedi).

## 1b IL-01
- `MeshId` dosyasında skin olan her MeshPart iskeletli çizilir (hazır karakter veya `project://*.glb`); Animator kemik adlarıyla sürer. Testler `render/tests/custom_skin.rs`, `luau/tests/animation.rs`.
- Sınır: dış buffer'lı `.gltf` kutu çizilir; paketlenmiş oyun `assets/` taşımıyor; yüzey dokusu yok; Studio'da fare seçimi kutu vekilini kullanır. Gerçek pencerede denenmedi.

## 1c IL-05, IL-06
- Motor yalnız WalkSpeed ve AutoRotate okuyor. Yürüme/koşu/çömelme hızı ControlModule'da WalkSpeed yazarak (bırakınca geri verir), nişan/strafe dönüşü CameraModule'da. Çömelmede kapsül artık küçülmüyor (Roblox'ta yerleşik çömelme yok). Eski kayıtlı projelerdeki ControlModule hız değiştirmez; kaynak elle veya Restore ile güncellenmeli.

# Viewport turu (başlangıç 6bdc2bd)
- 0: CI audit işi eski baseline satırı yüzünden kırmızıydı; düşürüldü.
- 1a: Kutu, merkezi içinde kalan kilitsiz parçayı/üst Model'i alır (arkadakiler ve görünmezler dahil), Locked zeminden başlar, Shift/Ctrl ekler-çıkarır, Esc iptal. Tıklama üst Model'i, Alt+tıklama parçayı seçer. Görüntü `shots/marquee.png` (`--drag`). İskeletli mesh seçimi Size kutusuyladır (poz izlenmez).
- 1b: Seçim dolgusu `viewport.toml` `fill = 0`; yalnız kontur.
- 1c: Sağ üstte yön küpü (`data/config/view_cube.toml`): yüz tıklaması kamerayı çevirir, hizalıyken 4 ok; tıklama sahneye geçmez. `shots/view-cube.png`.
- TAMAMLANMADI: 1 gerçek pencerede denenmedi.
- 2: Explorer sağ tık menüsü Studio/Rustudio sırasında, `data/config/explorer_menu.toml`. Eklenen: Insert Part, Import Model (.snmodel), Select Children, Zoom to, OBJ/glTF, GUI için Group as Frame.
- TAMAMLANMADI: Copy As, Solid Modeling, Add Comment, Orientation Indicator, Package, Roblox yükleme girdileri motor desteği olmadığı için menüde yok. Gerçek pencerede denenmedi.
- 3: Output tek seçilebilir metin (sürükle, Ctrl+A/C, sağ tık Copy/Copy All/Clear), Options: Show Timestamp/Context (kapalı), Clear On Play (kapalı). "Studio ready", GPU adı, Play/Run/Paused ve başarılı betik özeti kalktı; hata ve uyarılar duruyor. Kaynaklı satıra tıklamak betiği açar. `shots/output.png`.

# Editör, arayüz ve karakter turu (başlangıç 0b7e1b7)
- 0: Windows CI kırmızısı `gpu_skinned` seçim testiydi (`fill = 0` sonrası boya yok). Test boya gücüne göre bekliyor; yerelde lavapipe ile 10/10.
- 1: Script editör: otomatik `end`/`until`, girinti (sekme), closer geri alma, yorum/dize içinde eşleme yok, `()` ile tamamlama, tam kelime bul, Replace ilerler, F3, Shift+Alt+ok, undo imleci değişikliğe götürür. Testli.
  TAMAMLANMADI: bul/değiştirde regex, tüm betiklerde arama, snippet; gerçek pencere.
- 2: Üst bar/paneller Rustudio düzeninde: Home'da Import, Material, Color, Group; panel başlıkları ortalı (`dock_fill_tabs`); alt durum şeridi kapalı (`layout.toml` `status_bar`). `shots/ui-before.png`, `shots/ui-after.png`.
  TAMAMLANMADI: Toolbox, Terrain, Character, panel ayırma (pop-out) yok.
- 3a: IL-10: kamera projeksiyonu motor API'si (Edit dahil), başlangıç betiği silindi. Eski varsayılan modüller artık sessizce güncel sürümle değiştirilmiyor; kaydedildiği gibi çalışır, Output Restore'u söyler (eski projede karakter, Restore'a kadar hareket etmez).
- 3b IL-07: Studio eski (işaretsiz) yeri açınca varsayılanları Explorer'a bir kez görünür ekleyip işaretliyor; silinen geri gelmiyor. CLI/Player'da işaretsiz dosya için eski uyumluluk sürüyor.
- 3b IL-09: blok karakter artık spawn sırasında Rust ile kurulmuyor; StarterPlayer sağ tık "Use Block StarterCharacter" düzenlenebilir model koyar. `RigType=primitive` kullanan eski yer bu menüyü bir kez kullanmalı.

# Arayüz 1:1 turu (başlangıç 6b842a1)
- 1: Sağ tık menüsü `ui/widgets/popup_menu.rs` (Explorer, Output, Assets): içerik genişliği (min 200), tek sağa hizalı kısayol sütunu, hover alt menü (yana, ilk satır hizalı), testli. `shots/context-menu.png`; ölçüler `widget_metrics.toml` `popup_*`.
- 2: Yön küpü yeniden: 92×92, sağdan 100, yuvarlatılmış gövde, yüzeyle dönen yazı, hover, eksenler, oklar. `shots/view-cube.png`. İki madde de gerçek pencerede denenmedi.
- 3: Stüdyonun kendi başlık çubuğu (`chrome/title_bar.rs`, `data/config/window.toml`): menüler, ortada yer adı, küçült/büyüt/kapat (kapat hover kırmızı), sürükle/çift tık, 4 px kenardan boyutlandırma; kapatma kaydedilmemiş uyarısından geçer; Studio Settings "Use the system title bar". `shots/title-bar.png`.
  TAMAMLANMADI: Windows 11 Snap Layouts açılır kutusu (büyüt düğmesinde hover; Win32 subclass gerekir). Windows'ta hiç denenmedi (snap, DPI, büyütülmüş pencere dahil).
- 4: Gezgin/Properties okları dolu üçgen, Properties yazısı 12.5, Output başlığı çöp + dişli (kopyala sağ tıkta), panel başlığında "ayrı pencerede aç" (`dock/popout.rs`, işletim sistemi penceresi; kapatınca yerine döner). `shots/ui-panels.png`.
  TAMAMLANMADI: ayrılmış pencereler yerleşim dosyasına kaydedilmiyor; Toolbox/Terrain/Character panelleri yok (motor özelliği gerekir); ayrı pencere gerçek pencerede denenmedi.

# Studio ve motor (18dc4ac sonrası)
- 4.1 Sentez logosu oynatma satırından File önüne taşındı. Menü satırı 28, başlık 32 punto.
  Başlık ölçüleri için menu_mark_fits_caption eklendi.
- 4.2 Menü ve metin renkleri 1c0e264 kaynak değerlerine alındı. Ribbon seçimi üzerindeki parlaklık çarpanı kaldırıldı.
  widget_states_follow_palette açık menü, hover, seçim ve arka planı denetler.
- 4.3 Aynı araç komutu tekrar verilince seçim kalkar. Play araçsız başlar, Stop eski araca döner.
  tools_toggle_and_play_restores_edit_tool beş komutu denetler.
- 4.4 inserted_gui_has_visible_bounds Frame için 0×0 ile başarısız oldu. Ekleme kuralları TOML'da, tüm GuiObject arka planları ortak çizimde. Play'de araç seçilince birincil tuş oyundan ayrılıyor.
  TAMAMLANMADI: Görsel içerik ve özel sınıf çizimleri, farklı DPI ve üst inset eşliği.
- 4.5 Tek panelde düz panel_dark başlık, diğer yapraklarda dar sekme. only_lone_panels_get_headers kapsamı denetliyor.
  X11'de File önündeki tek logo, Select kapalı durumu, başlıklar ve sayaç Edit/Play görüntüleri incelendi. TAMAMLANMADI: Bire bir piksel eşliği.
- X11 Player sayacı tıklamada 1 oldu. Önceki Mesa ile MSAA ve cam testleri kırmızıydı, Mesa 26.1.6 lavapipe ile ikisi geçti.
  TAMAMLANMADI: Toplu test sürüyor. Menü açma testi logo yerine File düğmesini hedefleyecek şekilde güncellendi.
- 4.6 Regex ve yakalama grupları, All Scripts satır bağlantıları, TOML snippet'leri (fnlocal, ifthen, forip) tamamlama listesinde.
  TAMAMLANMADI: Çoklu snippet durakları yok. X11'de ScreenGui seçim tutamakları shots/gui-selected-x11.png içinde.
  67 editör testi geçti. TAMAMLANMADI: Gerçek pencerede betik sekmesi açma denemesi sahnede kaldı, arama çubuğu görsel onayı açık.
- 4.6 X11 tekrarında Explorer üzerinden Main açıldı, Ctrl+F ve All Scripts görünümü shots/editor-x11.png ile kontrol edildi.
  4.1–4.5 için Mesa 26.1.6 ile 12 GPU, 10 skin ve 3 performans testi geçti. 10 bin parça eşiği aynı.
- 4.7 BallSocket salınımı için iki açısal eksen Rapier koni sınırına bağlandı. X ekseni twist ayarları ayrı.
  TAMAMLANMADI: Çapraz salınım ve serbest twist için ball_cone_limits_diagonal_swing_without_locking_twist doğrulaması bekleniyor.
- 4.8 CFrame XYZ ve YXZ dönüş sıraları, ToOrientation ve eş kurucular. Tekil açılar ve matris çarpımları için Luau testi eklendi.
  TAMAMLANMADI: Mevcut oyunlarda birleşik açı uyumluluğunun doğrulanması.
- 4.8 Paketleme, assets ağacını alt dizinlerle hedefin yanına kopyalar. Player, gömülü oyun için yürütülebilir dosyanın klasörünü kullanır.
  TAMAMLANMADI: Paketleme testi çalıştırılacak. Sembolik bağlantılar taşınmaz.
- 4.8 İskeletli seçimde shader ile aynı kemik matrislerinden üçgen testi kullanılıyor. Tıklama, sürükleme ve hover poz verisi alıyor.
  TAMAMLANMADI: pick_tracks_palette_motion ile eski ve yeni konumu ve gerçek pencere davranışını doğrula.
- 4.8 Pop-out panellerin işletim sistemi konumu ve iç boyutu yerleşim JSON'unda saklanıyor. Eski dosyalarda pencere listesi boş.
  TAMAMLANMADI: Negatif koordinat dönüş testi ve çok monitörlü gerçek pencere kontrolü.
- 4.8 Kamera betiği oyuncunun mesafe sınırlarını ve birinci şahıs kilidini kullanır. Animate geçişlerinde bitiş geri çağrıları oynatım kimliğini denetler.
  TAMAMLANMADI: Birinci şahıs ve kısa düşüş testleri ile fare hissi doğrulaması.
- 4.8 Humanoid düşme ve ragdoll olayları, ayağa kalkış, ayrılan oyuncunun yeniden doğma iptali ve Tool kuşanma, bırakma, etkinleştirme API'leri eklendi.
  TAMAMLANMADI: Tool tutuş eklemi, otomatik giriş, karakter ve yeniden doğma regresyonlarının çalıştırılması.
- 4.8 Clippy'nin sabit uzunluklu üçgen dizisi uyarısı için as_chunks kullanıldı.
  4.1–4.5 Studio 320 geçti, 6 mevcut test yok sayıldı. Referans ölçülerinden hesaplanan File tıklaması geçti.
- 4.8 ControlModule kuşanılan Tool için yapılandırılan girişe, ManualActivationOnly ve odak kaybına bakıyor.
  Hedefli 14 regresyon geçti. TAMAMLANMADI: Otomatik giriş testi ve tüm çalışma alanı denetimi sürüyor.
- IL-04 dalında 33 karakter testi geçti. 398b46d değişiklikleri, yeni karakter testleri de korunarak motor WIP dalına aktarıldı.
  TAMAMLANMADI: Birleşik sürümün fizik, çalışma zamanı ve Studio testleri bitmeden main'e alınmayacak.
- 4.4 Rustudio mech.rs üst boşluğu 58. Studio Insert, IgnoreGuiInset=false yazar. Açık false ortak düzen ve isabet alanını küçültür, eski kayıtlarda eksik değer tam ekran kalır.
  TAMAMLANMADI: Yeni ölçek, tıklama ve Insert testleri ile yerel pencerede inset doğrulaması bekleniyor.
- 4.8 Kamera, saydamlık değiştiricisini ilk değere geri alır. Betiğin kamera geçişi sırasında yazdığı farklı değer korunur.
  Kilitli birinci şahıs testi önceki değerin korunmasını da denetliyor. Karakter ve GUI davranışları CHARACTER.md içinde güncellendi.
- Yön küpü: perspektifli, köşeleri paylaşan tam yüzler; her açıda kapalı olduğu alan testiyle denetleniyor.
- GUI: ImageLabel/ImageButton (project:// görsel, ScaleType Stretch/Fit/Crop), ScrollingFrame (tekerlek, kırpma, çubuk), UICorner, UIListLayout, UIPadding, AbsolutePosition/Size/ContentSize ortak yerleşimde. X11'de Play: shots/gui-play-x11.png; TextButton tıklaması sayacı artırdı.
  Zemini olmayan denemede sayaç sıfırlanıyordu: karakter boşlukta ölüp ResetOnSpawn GUI'yi yeniliyor (hata değil).
  TAMAMLANMADI: Slice/Tile, liste Wraps/Flex, UIGridLayout, yuvarlak köşeli kırpma, görünmeyen öğelerin Absolute değerleri, sürükleyerek kaydırma.

# Tutuş, GUI ve arayüz turu (başlangıç 272728d)
- 1 T pozu: tek seferlik iniş/sıçrama klibi bitince yerine geçen olmadan sönüyor, bağlama pozu görünüyordu; Animate klip bitmeden devrediyor, ilk karışım solmadan başlıyor. Test `runtime/tests/grip.rs`. Eski kayıtlı Animate kaynakları Restore ile güncellenir.
- 2 Tool: `RightGrip` (iskelette RigidConstraint, parça elde Weld), Grip*, bırakma/ölüm temizliği, 1-9 ve Backspace (ControlModule). Kemik üzerindeki RigidConstraint Tool'suz da çalışır (`luau/src/joints.rs`).
- 3 GUI: Slice/Tile, Wraps/Flex, UIGridLayout, CanvasGroup yuvarlak kırpma, görünmeyenlerin Absolute değerleri, sürükleyerek kaydırma.
  TAMAMLANMADI: CanvasGroup metni yalnız dikdörtgen kırpar; iç içe maskede yalnız en yakını.

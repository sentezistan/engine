# Asset Manager

## Stable project references

In a folder project, assigning an image, audio file or model through the Content picker, drag and drop, mesh tools or Copy ID creates a `project://id:` reference. The project stores the mapping in `assets/.sentez-resources.toml`. Keep this file with the project in version control. The sibling lock file carries no resource data. Browsing alone creates neither file.

Rename through Asset Manager to keep the ID. The project can be copied or exported with its assets. A scene saved before the rename still resolves the new location. Manual moves outside Studio require updating the mapping. Existing path references remain valid, and Studio retains the old file when needed for path-based undo or saved references. Embedded model dependencies and paths typed in scripts still use filenames. Delete through Studio to retire an ID before reusing the filename.

Use **Rename or Move** with a path relative to the assets folder, for example `models/ship.gltf`. The destination folders must already exist. Keep the file extension unchanged. Moving a model copies external files requested by the importer, leaving originals available for other models. A conflicting file stops the move. Identical dependencies can be shared. Moving a texture on its own does not rewrite filenames inside model files.

**Copy Path** copies the visible path. **Copy ID** provides a stable reference for supported project assets.

**Used by models** lists project models referencing a file, including models outside the current scene. Asset Manager checks glTF and GLB buffer and image URIs, OBJ material libraries and their diffuse maps. Click a listed model to inspect it. Rename, move and delete controls stay unavailable while indexing and for known model dependencies. Refresh after external changes. A warning indicates an incomplete scan, so unlisted files may still be in use. Script strings are outside this scan.

## Image reuse

Previews, GUI, decals, sky images and material overrides share decoded RGBA pixels by canonical file path, modification time and byte length. An ID and a path pointing to the same file share a decode. The default cache retains up to 64 MiB across 256 entries. In-flight decodes, active users and GPU allocations have separate lifetimes. Oversized images can be used without evicting the entire cache. Active project uploads check for changed or newly available files on the configured refresh interval. A redraw is required. Refresh the Asset Manager for external changes to its thumbnails.

## Project fonts

Put local TTF or OTF files directly in `assets/fonts` before opening the project. Select a project entry under **Properties → FontFace** on a text object, or set `label.FontFace = "project://fonts/Title.ttf"` in Luau. The editor, player and CLI share the same family lookup. Restart Studio to rescan files added to an open project.

The loader considers the first 16 matching files in filename order with a combined 16 MiB budget. It skips invalid files and symbolic links. Missing faces use the host's proportional fallback. Configure these limits and built-in style aliases in `data/config/engine/fonts.toml`.

## Browsing in Studio

The top bar provides folder history, breadcrumbs, search, a type filter, sort
order, grid/list switching, details, import and refresh. The sidebar shows
local and built-in folders with counts. Drag the divider to resize it.
The bottom bar counts the filtered items and adjusts thumbnail size in grid view.
Double-click an item to open its details. In a small dock the folders and
details replace the grid temporarily. The sidebar toggle or close button returns
to the results. Only visible rows request thumbnails.

The layout follows the interaction patterns in Rustudio's Asset Manager
(`src/asset_manager/ui.rs` and `local.rs`). Sentez uses its own controls,
bundled Tabler icons, theme, local inventory and project actions.

Studio, rendering and package checks resolve project IDs through
`sentez_types::asset_id::project_file`. Each component must be a file name.
Absolute paths, parent components and symbolic links are rejected. Package
diagnostics inspect reflected content properties, so an object name starting
with the project scheme does not count as an asset dependency.

The browser and Content picker use the same background inventory code. Built-ins
are available while project directories are scanned. The picker holds one snapshot
per open menu. Reopen it or use Refresh in the browser for external changes.
Switching documents or saving to a different path invalidates the old result.
Only paths and file names cross the worker boundary. Luau and the DataModel stay
on the editor thread.

Image tiles use a separate decoder thread. The editor uploads completed thumbnails
to egui. `thumbnail_queue` in `data/theme/assets.toml` limits both channels and
the number of uploads per redraw. Refresh drops the old channels and texture cache.

The v0.10.4 browser separates search, import and DOM usage discovery. This local implementation shares one catalog between the Output dock's Asset Manager tab and the … menu on editable Content and ContentId fields. No network or platform inventory is involved.

- `builtin://materials/` indexes the embedded material maps. `builtin://sky/` includes clouds, clear and two celestial defaults. The two sky background PNGs are previews; the GPU panorama uses the original cloud data. `builtin://samples/` holds an original pyramid OBJ and synthesized chime WAV. Copy creates a distinct project file.
- `project://` is relative to `assets/`. Refresh scans nested directories without traversing symlinks. Import checks PNG/JPEG decoding, WAV container signatures and simple OBJ vertices and positive face indices. It never overwrites another file. Importing a mesh or audio resource does not itself provide a mesh renderer or audio player.
- Select an image for a thumbnail. Find uses selects referencing instances. Rename updates matching content properties in the open scene; save the scene after renaming. Filesystem operations are not covered by scene undo. Deleting an in-use file is blocked. Missing sky images use analytic shading. References survive serialization even when the file is missing.

Verification: `asset_round_trip` checks invalid bytes and path traversal, duplicate import prevention, binding to a Sky face, scene save/reload, usage discovery and a missing image. Desktop file selection and non-image previews are not covered by this test.

Rustudio v0.10.4 asset_manager/ui.rs separates scope, search, grid/list and details. Here the roots are built-in and project, not online accounts. Browse nested path prefixes, resize previews and drag an ID to an editable Content field. Right-click Rename focuses the inspector; Delete requires confirmation; Find Usages refreshes the selection and paths. Import validates PNG/JPEG, WAV or OBJ before creating a file. `--assets --screenshot path` isolates the real panel.

## 3D model import (`sentez-import`)

Status: **importer layer done and tested; Studio integration not done** (see the table).

* Formats are data: `data/config/engine/import_formats.toml` (`glTF 2.0` `.gltf/.glb`, `Wavefront OBJ`) plus size/vertex/node limits. `FormatRegistry` maps a file name to an importer implementing `ModelImporter`.
* Output is the neutral `ImportedModel` with nodes, geometry, materials, skins and animation clips. Materials reference shared encoded images by index. The GPU samples base colour as sRGB and normal and metallic-roughness maps as linear data. A primitive uses one UV set, selected in that channel order with UV0 as fallback. Separate simultaneous UV sets remain unsupported. glTF stores roughness in green and metalness in blue. Individual scalar overrides read red.
* Studio lists source maps on MeshPart. Set a map on SurfaceAppearance to override that channel. Clearing the override restores the source. For external models, put dependencies inside the destination asset folder before importing the model. Parent paths and links are rejected. The model and resolved files share a byte budget.
* glTF: triangles, strips and fans; GLB chunk, `data:` URIs and external files through `ImportContext::resolver`. OBJ: `o`/`g` groups become nodes, `usemtl` splits primitives, `.mtl` `Kd`/`d`/`map_Kd` through the resolver, negative indices, polygon fan triangulation, vertex de-duplication.
* Robustness: `validate` rejects out-of-range indices, joints, material and node references, non-finite positions, unsorted keys; the registry converts importer panics into `Malformed` errors. Messages are sentences naming the format and cause ("Malformed OBJ file: line 2: index 4 is out of range").
* Evidence (`cargo test -p sentez-import`): `UAL1_Standard.glb` imports with 65 joints, 43 clips, one skinned mesh of two primitives, weights summing to 1, rest-pose joint matrices equal to identity (validates inverse bind + hierarchy), `Walk_Loop` moving the left foot, hierarchy equal to `data/characters/default/rig.toml`, truncated / corrupted / garbage input giving errors, OBJ cube with quads, UV and material, size-limit rejection.

| Requirement | State |
|---|---|
| glTF/OBJ parsing, hierarchy, materials, normals, UV, skin, weights, clips | done (tests above) |
| Importer trait + data format registry | done |
| Corrupt file does not crash, readable error | done |
| Asset Manager drag-and-drop and "Import 3D" command, MeshPart/Model instances in Workspace, MeshId/TextureID binding, `.snplace` embedding | **not done** |
| Convex hull / trimesh collision from imported meshes, instanced drawing of repeated meshes | **not done** |
| GPU skinning, Bone/Motor6D creation, clip playback in the renderer, skinned-pixel test | **not done** |

## Surface images (`data/assets/surfaces/`)

`builtin://surfaces/baseplate.png` and `builtin://surfaces/spawn.png` are original, procedurally drawn images; their source is `tools/gen_surface_textures.py` (`python3 tools/gen_surface_textures.py data/assets/surfaces`, needs Pillow). Both are white with alpha, so the Part colour shows through. The Baseplate template tiles the first on the plate (16 studs) and puts the second on the SpawnLocation.

`Decal` and `Texture` are drawn by the GPU viewport, the CPU depth renderer and the Player painter from the same quad list (`sentez-render/src/surface.rs`: face, `Color3`, `Transparency`, `ZIndex`, tiling and offsets). Settings are in `data/theme/viewport.toml` `[surface]`. Tests: `surface::tests`, `baseplate_matches_studio_defaults`, `surface_module_validates`. Limits: only box-shaped Parts; `Rotation`, `UVScale`, `UVOffset` and the PBR maps are ignored; the GPU and CPU backends remap alpha so a faint decal composites as it would in sRGB (exact for grey Parts and images, approximate for coloured ones); the tile origin is the face's top left corner and has not been compared with Roblox Studio.

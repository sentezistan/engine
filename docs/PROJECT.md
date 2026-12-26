# Local projects

## Project library

New projects and folder copies go to **Documents → Sentez Engine → Projects → project name**.
Windows uses the registered Documents location, including OneDrive redirection. On other
platforms Studio reads the XDG Documents setting and falls back to the user's Documents
folder. Studio creates the library on first project creation. Existing projects stay in place.

Home lists valid project folders in the library and recent external projects, deduplicated
by their scene path and sorted by the scene's last modification time. Search by name or
refresh to pick up changes on disk. Open folder and Open file still support existing projects.

Cards use the reference renderer with the saved camera or the default view if it is missing.
Template cards render the initial scene. These previews do not run Luau, start Play, or
write thumbnails into a project. GPU-only effects may look different in the viewport.

## Recovery copies

Studio schedules a separate snapshot after 120 seconds of unsaved editing in a named place.
The interval and suffix live in `data/config/studio/editor_defaults.toml`. A file such as
`game.snplace.sentez-recovery-<timestamp>` sits beside the original. The timestamp identifies
the copy, and its modification time identifies the latest write. Further writes in the same
session reuse it. Historical copies are retained. Play, unnamed documents and unchanged
revisions do not produce snapshots.

Opening a readable place with a newer copy offers a choice before editing. Keep the saved file
or open the latest copy as an unsaved document. Save the recovered scene under a new name.
The copy covers scene data and script sources only. It does not duplicate external assets.
Choosing the saved file leaves the copy available until a newer manual save supersedes it.

## Folder contents

The native window starts at Home unless a path was supplied. Screenshot and benchmark fixtures use explicit editor sessions. Like v0.10.4 `start_page.rs`, Close returns to a list of local history and templates. Unlike its cloud and sync workflows, Sentez works offline.

Choose a parent directory, a new single-component name, and a bundled template. Creation never adopts an existing directory. A version 1 folder contains:

- `project.sentez`: JSON object, numeric `version` 1 and nonempty `name`.
- `game.snplace`: authoritative scene including script sources.
- `assets/` and `scripts/`: project files; scripts here do not implicitly execute.
- `.sentez/`: private metadata directory, not copied by Save As.

Open Project selects the folder. The manifest, place and required directories must exist before replacing the editor session. Save writes the current place. Project Save As creates a new folder, copies local assets and scripts without following links, and writes the current model. Home can also open legacy `.snplace` files directly. Recent paths are deduplicated in `recent.json` under Studio's user configuration directory (15 most recent first). A stale entry produces an error instead of creating an empty project.

For legacy conversion choose File → Save as Project Folder. Open from File and Open Project pass through the same dirty-state guard. Tests cover conflicts, missing and malformed manifests, invalid names, deduplicated history, template instantiation and returning to Home. OS folder dialogs require desktop verification.

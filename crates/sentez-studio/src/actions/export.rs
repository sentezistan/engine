use crate::app::StudioApp;

impl StudioApp {
    /// File > Export: `exports/<name><exe suffix>` next to the place = this executable + embedded place.
    pub fn export(&mut self) {
        export_with(&mut self.session, EditorSession::save_to, package);
    }
}
use crate::session::EditorSession;
use std::path::PathBuf;
fn export_with(
    s: &mut EditorSession,
    save: impl FnOnce(&mut EditorSession, PathBuf) -> Result<(), crate::session::SaveError>,
    pack: impl FnOnce(&EditorSession, PathBuf),
) {
    let Some(place) = s.path.clone() else {
        s.error(sentez_types::text::get(
            "studio_export.save_the_place_before",
        ));
        return;
    };
    if save(s, place.clone()).is_ok() {
        pack(s, place);
    }
}
fn package(s: &EditorSession, place: PathBuf) {
    let Some(player) = std::env::current_exe().ok() else {
        s.error(sentez_types::text::get(
            "studio_export.cannot_locate_the_running",
        ));
        return;
    };
    let out_dir = place
        .parent()
        .unwrap_or(std::path::Path::new("."))
        .join("exports");
    let stem = place
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "game".into());
    let out = out_dir.join(format!("{stem}{}", std::env::consts::EXE_SUFFIX));
    let result = sentez_project::place::to_json(&s.dm.borrow())
        .map_err(|e| e.to_string())
        .and_then(|json| {
            std::fs::create_dir_all(&out_dir)
                .map_err(|e| e.to_string())
                .map(|_| json)
        })
        .and_then(|json| {
            sentez_project::pack::build_executable(&player, json.as_bytes(), &out)
                .map_err(|e| e.to_string())
        })
        .and_then(|()| sentez_project::pack::copy_assets(&place, &out).map_err(|e| e.to_string()));
    match result {
        Ok(skipped) => {
            for link in skipped {
                s.error(sentez_types::text::fill(
                    "studio_export.skipped_link",
                    &[&link.display()],
                ));
            }
            s.info(sentez_types::text::fill(
                "studio_export.exported_standalone_game",
                &[&out.display()],
            ));
        }
        Err(e) => s.error(sentez_types::text::fill(
            "studio_export.export_failed",
            &[&e],
        )),
    }
}

#[test]
fn save_gate_rejected() {
    let mut s = EditorSession::new();
    s.path = Some("fake.snplace".into());
    let mut calls = 0;
    export_with(
        &mut s,
        |_, _| Err(crate::session::SaveError::Write),
        |_, _| calls += 1,
    );
    assert_eq!(calls, 0);
}

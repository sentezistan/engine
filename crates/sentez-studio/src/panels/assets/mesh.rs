use super::{import, is_model, root, Assets, EditorSession};
use sentez_types::{names as n, text, Color3, InstanceId, Variant, Vector3};
use std::{fs, io, path::PathBuf, sync::mpsc};

pub(super) struct Pending {
    epoch: u64,
    dir: PathBuf,
    result: mpsc::Receiver<io::Result<String>>,
}

impl Pending {
    pub(super) fn start(epoch: u64, dir: PathBuf, path: PathBuf, ctx: egui::Context) -> Self {
        let (tx, result) = mpsc::channel();
        let target = dir.clone();
        std::thread::spawn(move || {
            let read = || {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default();
                if is_model(name) {
                    let size = path.metadata()?.len() as usize;
                    let limit = sentez_render::mesh_byte_limit();
                    if size > limit {
                        return Err(io::Error::other(sentez_import::ImportError::TooLarge {
                            size,
                            limit,
                        }));
                    }
                }
                import(&target, name, &fs::read(&path)?)?;
                Ok(format!(
                    "{}{name}",
                    sentez_types::asset_id::project_prefix()
                ))
            };
            let _ = tx.send(read());
            ctx.request_repaint();
        });
        Self { epoch, dir, result }
    }
}

impl Assets {
    pub(crate) fn finish_import(&mut self, s: &mut EditorSession) {
        if let Some(job) = &self.assignment {
            if job.epoch != s.documents.epoch
                || s.is_playing()
                || job.selection != s.selection
                || root(s).as_ref() != Some(&job.dir)
            {
                self.assignment = None;
            } else {
                match job.size.try_recv() {
                    Ok(Ok((size, textured))) => {
                        let size = size * (job.meters / crate::units::world_to_meters());
                        match assign(
                            s,
                            job.target,
                            &job.id,
                            Vector3::from_glam(size.max(sentez_types::glam::Vec3::splat(
                                crate::config::gizmo().scale.min_size,
                            ))),
                            job.label,
                            textured,
                        ) {
                            Ok(obj) => s.select(obj, false),
                            Err(e) => s.error(e.to_string()),
                        }
                        self.assignment = None;
                    }
                    Ok(Err(error)) => {
                        s.error(error);
                        self.assignment = None;
                    }
                    Err(mpsc::TryRecvError::Empty) => {}
                    _ => {
                        s.error(text::get("studio_assets.invalid_mesh"));
                        self.assignment = None;
                    }
                }
            }
        }
        let Some(job) = &self.pending else { return };
        let result = match job.result.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err(io::Error::other(text::get("studio_assets.invalid_mesh")))
            }
            Ok(r) => r,
        };
        let current = s.documents.epoch == job.epoch && root(s).as_ref() == Some(&job.dir);
        let job_epoch = job.epoch;
        self.pending = None;
        self.status.clear();
        if !current {
            return;
        }
        match result {
            Ok(id) => {
                self.refresh();
                self.imported = Some((job_epoch, id.clone()));
                self.size = super::asset_size(s, &id);
                self.rename = id.rsplit('/').next().unwrap_or_default().to_owned();
                self.selected = id;
                self.status = text::get("studio_assets.asset_imported").into();
                s.info(self.status.clone());
            }
            Err(e) => {
                s.error(e.to_string());
                self.apply(Err(e));
            }
        }
    }
}

pub(super) struct Assignment {
    meters: f32,
    epoch: u64,
    selection: Vec<InstanceId>,
    dir: PathBuf,
    target: Option<InstanceId>,
    id: String,
    label: &'static str,
    size: mpsc::Receiver<Result<(sentez_types::glam::Vec3, bool), String>>,
}
pub(super) fn controls(
    ui: &mut egui::Ui,
    s: &mut EditorSession,
    id: &str,
    pending: &mut Option<Assignment>,
    unit: &mut usize,
) {
    let target = s
        .selection
        .first()
        .copied()
        .filter(|&obj| s.selection.len() == 1 && s.dm.borrow().is_a(obj, n::MeshPart));
    let meters = if target.is_none() && sentez_render::unitless_model(id) {
        let units = crate::units::model_units();
        egui::ComboBox::from_id_salt("mesh_unit")
            .selected_text(&units[*unit].label)
            .show_ui(ui, |ui| {
                for (index, u) in units.iter().enumerate() {
                    ui.selectable_value(unit, index, &u.label);
                }
            });
        units[*unit].meters
    } else {
        1.
    };
    let label = text::get(if target.is_some() {
        "studio_assets.apply_mesh"
    } else {
        "studio_assets.insert_mesh"
    });
    if ui
        .add_enabled(pending.is_none(), egui::Button::new(label))
        .clicked()
    {
        let Some(dir) = root(s) else { return };
        let ctx = ui.ctx().clone();
        let Some(id) = super::reference(s, id) else {
            return;
        };
        let (tx, size) = mpsc::channel();
        *pending = Some(Assignment {
            meters,
            epoch: s.documents.epoch,
            selection: s.selection.clone(),
            dir: dir.clone(),
            target,
            id: id.clone(),
            label,
            size,
        });
        std::thread::spawn(move || {
            let _ = tx.send(sentez_render::mesh_details(&dir, &id));
            ctx.request_repaint();
        });
    }
}

fn assign(
    s: &mut EditorSession,
    target: Option<InstanceId>,
    id: &str,
    size: Vector3,
    label: &str,
    textured: bool,
) -> Result<InstanceId, sentez_dom::DomError> {
    s.try_edit(label, |dm| {
        let obj = if let Some(obj) = target {
            obj
        } else {
            let ws = dm.get_service(n::Workspace)?;
            let obj = dm.create(n::MeshPart)?;
            dm.set_property(obj, n::Anchored, Variant::Bool(true))?;
            dm.set_property(obj, n::Color, Variant::Color3(Color3::new(1., 1., 1.)))?;
            dm.set_property(obj, n::Size, Variant::Vector3(size))?;
            dm.set_parent(obj, Some(ws))?;
            obj
        };
        dm.set_property(obj, n::MeshId, Variant::Content(id.into()))?;
        if textured
            && dm
                .find_first_child_of_class(obj, n::SurfaceAppearance)
                .is_none()
        {
            let appearance = dm.create(n::SurfaceAppearance)?;
            dm.set_parent(appearance, Some(obj))?;
        }
        Ok(obj)
    })
}

#[test]
fn replacing_mesh_preserves_dimensions_and_undo_restores_source() {
    let mut s = EditorSession::new();
    let size = Vector3::new(4., 2., 1.);
    let obj = assign(&mut s, None, "project://first.obj", size, "insert", false).unwrap();
    assign(
        &mut s,
        Some(obj),
        "project://second.glb",
        Vector3::new(1., 1., 1.),
        "replace",
        true,
    )
    .unwrap();
    assert_eq!(
        s.dm.borrow().property(obj, n::Size),
        Some(Variant::Vector3(size))
    );
    let child =
        s.dm.borrow()
            .find_first_child_of_class(obj, n::SurfaceAppearance)
            .unwrap();
    s.undo();
    assert_eq!(s.dm.borrow().parent(child), None);
    assert_eq!(
        s.dm.borrow().property(obj, n::MeshId),
        Some(Variant::Content("project://first.obj".into()))
    );
}

use super::{dependencies::Index, files};
use crate::session::EditorSession;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

type Inventory = Arc<Vec<String>>;

#[derive(Clone, Default)]
pub(super) struct Catalog {
    source: Option<(u64, Option<PathBuf>)>,
    result: Arc<OnceLock<io::Result<Inventory>>>,
    dependencies: Arc<OnceLock<Index>>,
}

fn builtins() -> &'static Inventory {
    static IDS: OnceLock<Inventory> = OnceLock::new();
    IDS.get_or_init(|| {
        let mut ids: Vec<_> = sentez_render::BUILTINS.iter().map(|a| a.0.to_owned()).collect();
        ids.sort();
        Arc::new(ids)
    })
}

impl Catalog {
    pub(super) fn has_source(&self) -> bool {
        self.source.is_some()
    }

    pub(super) fn matches(&self, s: &EditorSession) -> bool {
        self.source.as_ref().is_some_and(|(epoch, path)| {
            *epoch == s.documents.epoch && path == &s.path
        })
    }

    pub(super) fn dependencies(&self) -> Option<&Index> {
        self.dependencies.get()
    }

    pub(super) fn start(&mut self, s: &EditorSession, ctx: &egui::Context) {
        self.scan(s, ctx, true);
    }

    pub(super) fn start_picker(&mut self, s: &EditorSession, ctx: &egui::Context) {
        self.scan(s, ctx, false);
    }

    fn scan(&mut self, s: &EditorSession, ctx: &egui::Context, models: bool) {
        self.source = Some((s.documents.epoch, s.path.clone()));
        self.result = Arc::default();
        self.dependencies = Arc::default();
        let Some(dir) = files::root(s) else {
            let _ = self.result.set(Ok(builtins().clone()));
            return;
        };
        // Each refresh owns a new destination. Late results cannot replace a newer project.
        let target = Arc::downgrade(&self.result);
        let dependencies = Arc::downgrade(&self.dependencies);
        let ctx = ctx.clone();
        let task = std::thread::Builder::new().spawn(move || {
            let mut ids = builtins().as_ref().clone();
            let scan = files::scan(&dir, &mut ids, || target.strong_count() == 0);
            if let Some(result) = target.upgrade() {
                let _ = result.set(scan.map(|()| {
                    ids.sort();
                    Arc::new(ids)
                }));
                ctx.request_repaint();
                if models {
                    if let Some(Ok(ids)) = result.get() {
                        let index = Index::build(&dir, ids, || dependencies.strong_count() == 0);
                        if let Some(slot) = dependencies.upgrade() {
                            let _ = slot.set(index);
                            ctx.request_repaint();
                        }
                    }
                }
            }
        });
        if let Err(error) = task {
            let _ = self.result.set(Err(error));
        }
    }

    pub(super) fn inventory(&self, ui: &mut egui::Ui) -> Inventory {
        match self.result.get() {
            Some(Ok(ids)) => return ids.clone(),
            Some(Err(error)) => {
                ui.weak(error.to_string());
            }
            None => {
                ui.spinner();
            }
        }
        builtins().clone()
    }
}

#[test]
fn switching_projects_discards_the_old_destination() {
    let mut s = EditorSession::new();
    let mut catalog = Catalog::default();
    let old = catalog.result.clone();
    catalog.start(&s, &egui::Context::default());
    assert!(catalog.matches(&s));
    old.set(Ok(Arc::new(Vec::new()))).unwrap();
    assert!(!catalog.result.get().unwrap().as_ref().unwrap().is_empty());
    s.path = Some("other.snplace".into());
    assert!(!catalog.matches(&s));
}

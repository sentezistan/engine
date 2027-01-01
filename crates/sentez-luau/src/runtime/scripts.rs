use super::*;

impl LuauRuntime {
    /// Compiles `source` and runs it as a coroutine (so `task.wait` works at top level).
    /// `script` becomes the chunk's `script` global. A runtime error is logged and still returns `Ok`.
    pub fn run_source(
        &self,
        source: &str,
        chunk_name: &str,
        script: Option<InstanceId>,
    ) -> Result<(), String> {
        match self.run_job(source, chunk_name, script) {
            JobOutcome::Compile(message) | JobOutcome::Start(message) => Err(message),
            JobOutcome::Ran | JobOutcome::Run(_) => Ok(()),
        }
    }

    pub(crate) fn run_job(
        &self,
        source: &str,
        chunk_name: &str,
        script: Option<InstanceId>,
    ) -> JobOutcome {
        self.entered(|| {
            let func = match compile(&self.lua, &self.shared, source, chunk_name, script) {
                Ok(func) => func,
                Err(e) => {
                    let message = crate::error_text::roblox_message(&e);
                    self.shared.log(LogKind::Error, message.clone());
                    return JobOutcome::Compile(message);
                }
            };
            let thread = match self.lua.create_thread(func) {
                Ok(thread) => thread,
                Err(e) => {
                    self.shared.log_error(&e);
                    return JobOutcome::Start(crate::error_text::roblox_message(&e));
                }
            };
            let outcome = match self.shared.run_as(script, || {
                scheduler::resume_checked(&self.lua, &self.shared, thread, ())
            }) {
                Ok(()) => JobOutcome::Ran,
                Err(message) => JobOutcome::Run(message),
            };
            self.pump();
            outcome
        })
    }

    /// Starts every enabled Script / LocalScript according to `data/config/engine/script_containers.toml`.
    /// Returns separate counts of found, started, error-free and failed scripts.
    pub fn run_scripts(&self) -> StartReport {
        let cfg = container_config();
        let jobs: Vec<(InstanceId, String, String)> = {
            let dm = self.shared.dm.borrow();
            dm.descendants(dm.root())
                .into_iter()
                .filter_map(|id| {
                    let class = dm.class(id)?;
                    let rule = if class == cfg.server.script_class {
                        &cfg.server
                    } else if self.mode() != RunMode::Server && class == cfg.client.script_class {
                        &cfg.client
                    } else {
                        return None;
                    };
                    if dm
                        .property(id, sentez_types::names::Disabled)
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false)
                    {
                        return None;
                    }
                    let mut cur = dm.parent(id);
                    let mut inside = false;
                    while let Some(p) = cur {
                        if dm.class(p) == Some(sentez_types::names::Prefab) {
                            return None;
                        }
                        if dm
                            .class(p)
                            .is_some_and(|c| rule.containers.iter().any(|r| r == c))
                        {
                            inside = true;
                            break;
                        }
                        cur = dm.parent(p);
                    }
                    if !inside {
                        return None;
                    }
                    let src = dm
                        .property(id, sentez_types::names::Source)
                        .and_then(|v| v.as_str().map(str::to_owned))
                        .unwrap_or_default();
                    Some((id, dm.full_name(id), src))
                })
                .collect()
        };
        let mut report = StartReport::default();
        for (id, name, src) in jobs {
            let outcome = self.run_job(&src, &name, Some(id));
            report.record(&name, outcome);
        }
        if self.mode() == RunMode::Play {
            self.entered(|| {
                crate::gameplay::invoke(&self.lua, &self.shared, "join");
                self.pump();
            });
        }
        report
    }

    /// Output lines describing `report`, worded by `data/config/engine/diagnostics.toml`.
    pub fn report_lines(&self, report: &StartReport) -> Vec<(LogKind, String)> {
        report.lines(&self.shared.diagnostics.config.start)
    }

    /// Output lines about default player scripts: those this run created, and `absent` ones it did not
    /// replace because the container already holds other scripts.
    pub fn defaults_lines(&self, absent: &[&str]) -> Vec<(LogKind, String)> {
        let text = &self.shared.diagnostics.config.defaults;
        let added = self.shared.defaults_added.borrow();
        let skipped: Vec<&str> = absent
            .iter()
            .copied()
            .filter(|name| !added.contains(name))
            .collect();
        let insert = &sentez_dom::starters::CONFIG.insert;
        [(&added[..], &text.added), (&skipped[..], &text.skipped)]
            .into_iter()
            .filter(|(names, _)| !names.is_empty())
            .map(|(names, template)| {
                (
                    LogKind::Info,
                    crate::diagnostics::render(template, &[&names.join(&text.separator), insert]),
                )
            })
            .collect()
    }

    /// Writes a host-bridge failure to Output with its context; repeats are counted, not repeated.
    pub fn report_bridge_error(&self, bridge: Bridge, detail: &str, error: &mlua::Error) {
        self.shared.report_bridge(bridge, detail, error);
    }

    /// `(class, member)` pairs with an implementation, Rust or Luau.
    pub fn implemented_members() -> HashSet<(String, String)> {
        let mut out: HashSet<(String, String)> = registry()
            .implemented()
            .map(|(c, m)| (c.to_owned(), m.to_owned()))
            .collect();
        let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
        if let Ok(rt) = LuauRuntime::new(dm, OutputLog::default(), RunMode::Server) {
            if let Ok(prelude) = rt.lua.named_registry_value::<Table>("sentez.prelude") {
                if let Ok(methods) = prelude.get::<Table>("methods") {
                    for pair in methods.pairs::<String, Table>().flatten() {
                        for m in pair.1.pairs::<String, Value>().flatten() {
                            out.insert((pair.0.clone(), m.0));
                        }
                    }
                }
            }
        }
        out
    }
}

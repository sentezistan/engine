use super::*;

impl DataModel {
    pub fn class(&self, id: InstanceId) -> Option<&str> {
        self.instances.get(&id).map(|i| i.class.as_str())
    }

    pub fn name(&self, id: InstanceId) -> &str {
        self.instances.get(&id).map(Instance::name).unwrap_or("")
    }

    pub fn is_a(&self, id: InstanceId, class: &str) -> bool {
        self.class(id).is_some_and(|c| self.db.is_a(c, class))
    }

    /// Reads a property: assigned value, else class default. Handles `ClassName` and `Parent`.
    pub fn property(&self, id: InstanceId, name: &str) -> Option<Variant> {
        let inst = self.instances.get(&id)?;
        match name {
            sentez_types::names::ClassName | "className" => {
                return Some(Variant::String(inst.class.clone()))
            }
            sentez_types::names::Parent => return Some(Variant::Ref(inst.parent)),
            _ => {}
        }
        if let Some(v) = crate::virtual_props::get(self, id, name) {
            return Some(v);
        }
        if let Some(v) = inst.props.get(name) {
            return Some(v.clone());
        }
        self.db.default_value(&inst.class, name)
    }

    /// Assigns a property after validating it against the reflection database.
    pub fn set_property(&mut self, id: InstanceId, name: &str, value: Variant) -> Result<()> {
        if name == sentez_types::names::Parent {
            return match value {
                Variant::Ref(p) => self.set_parent(id, p),
                Variant::Nil => self.set_parent(id, None),
                other => Err(DomError::TypeMismatch {
                    prop: sentez_types::names::Parent.into(),
                    expected: sentez_types::names::Instance.into(),
                    got: other.type_name().into(),
                }),
            };
        }
        if name == sentez_types::names::Team && self.class(id) == Some(sentez_types::names::Player)
        {
            return self.assign_team(id, value);
        }
        if let Some((real, v)) = crate::virtual_props::translate_set(self, id, name, &value) {
            return self.set_property(id, real, v);
        }
        // `UICorner.CornerRadius` is the shorthand that sets all four corners.
        if name == sentez_types::names::CornerRadius && self.is_a(id, sentez_types::names::UICorner)
        {
            for corner in [
                sentez_types::names::TopLeftRadius,
                sentez_types::names::TopRightRadius,
                sentez_types::names::BottomRightRadius,
                sentez_types::names::BottomLeftRadius,
            ] {
                self.set_property(id, corner, value.clone())?;
            }
        }
        let checked = self.checked_value(id, name, value, false)?;
        self.commit_property(id, name, checked);
        Ok(())
    }

    /// Validate independent writes before mutating the model or the undo journal.
    pub fn set_property_batch(
        &mut self,
        name: &str,
        changes: Vec<(InstanceId, Variant)>,
    ) -> Result<()> {
        use sentez_types::names as n;
        // Compound writes and world transforms can depend on earlier targets.
        if matches!(name, n::Parent | n::Team | n::CornerRadius)
            || crate::virtual_props::spatial(name)
        {
            let mut staged = self.clone();
            for (id, value) in changes {
                staged.set_property(id, name, value)?;
            }
            *self = staged;
            return Ok(());
        }
        let mut writes = Vec::with_capacity(changes.len());
        for (id, value) in changes {
            let (key, value) = match crate::virtual_props::translate_set(self, id, name, &value) {
                Some((key, translated)) => (key, translated),
                None => (name, value),
            };
            writes.push((id, key, self.checked_value(id, key, value, false)?));
        }
        for (id, key, value) in writes {
            self.commit_property(id, key, value);
        }
        Ok(())
    }

    fn commit_property(&mut self, id: InstanceId, name: &str, value: Variant) {
        if self.recording.is_some() {
            let assigned = self.instances[&id].props.get(name);
            let explicit_pivot = assigned.is_none() && name == sentez_types::names::WorldPivot;
            if self
                .property(id, name)
                .is_some_and(|old| old != value || explicit_pivot)
            {
                if let Some(rec) = &mut self.recording {
                    rec.push(Op::SetProperty {
                        id,
                        name: name.to_owned(),
                        old: assigned.cloned(),
                        new: value.clone(),
                    });
                }
            }
        }
        self.store_checked(id, name, value);
    }

    pub(crate) fn set_property_raw(
        &mut self,
        id: InstanceId,
        name: &str,
        value: Variant,
    ) -> Result<()> {
        if name == sentez_types::names::Parent {
            return match value {
                Variant::Ref(p) => self.set_parent_raw(id, p),
                _ => Ok(()),
            };
        }
        self.write_value(id, name, value, false)
    }

    fn palette_before(&self, id: InstanceId, name: &str) -> Option<Variant> {
        use sentez_types::names as n;
        if name == n::Color && self.is_a(id, n::BasePart) {
            self.property(id, n::BrickColor)
        } else {
            None
        }
    }

    fn notify_palette(&mut self, id: InstanceId, before: Option<Variant>) {
        let key = sentez_types::names::BrickColor;
        if before.is_some() && before != self.property(id, key) {
            // Color already recorded the change in the revision journal.
            self.events.push(DomEvent::PropertyChanged {
                id,
                name: key.into(),
            });
        }
    }

    pub(crate) fn clear_property_raw(&mut self, id: InstanceId, name: &str) -> Result<()> {
        let palette = self.palette_before(id, name);
        let inst = self.instances.get_mut(&id).ok_or(DomError::Missing(id))?;
        if inst.props.remove(name).is_some() {
            self.push_event(DomEvent::PropertyChanged {
                id,
                name: name.to_owned(),
            });
            self.notify_palette(id, palette);
        }
        Ok(())
    }

    /// Writes computed properties without granting scripts write access.
    pub fn set_runtime_property(
        &mut self,
        id: InstanceId,
        name: &str,
        value: Variant,
    ) -> Result<()> {
        self.write_value(id, name, value, true)
    }

    pub(crate) fn checked_value(
        &self,
        id: InstanceId,
        name: &str,
        value: Variant,
        internal: bool,
    ) -> Result<Variant> {
        let class = self.class(id).ok_or(DomError::Missing(id))?;
        let (_, member) = self
            .db
            .find_member(class, name)
            .ok_or_else(|| DomError::UnknownMember(name.to_owned(), class.to_owned()))?;
        let MemberKind::Property { ty, read_only, .. } = &member.kind else {
            return Err(DomError::UnknownMember(name.to_owned(), class.to_owned()));
        };
        if *read_only && !internal {
            return Err(DomError::ReadOnly(name.to_owned()));
        }
        if let Variant::Ref(Some(target)) = &value {
            if ty.name == sentez_types::names::ResourceSchema && !self.is_a(*target, &ty.name) {
                return Err(DomError::TypeMismatch {
                    prop: name.into(),
                    expected: ty.name.clone(),
                    got: self.class(*target).unwrap_or_default().into(),
                });
            }
        }
        coerce(name, ty, value)
    }
    pub(super) fn write_value(
        &mut self,
        id: InstanceId,
        name: &str,
        value: Variant,
        internal: bool,
    ) -> Result<()> {
        let value = self.checked_value(id, name, value, internal)?;
        self.store_checked(id, name, value);
        Ok(())
    }

    fn store_checked(&mut self, id: InstanceId, name: &str, value: Variant) {
        if self.instances[&id].props.get(name) == Some(&value) {
            return;
        }
        let palette = self.palette_before(id, name);
        let membership = matches!(
            name,
            sentez_types::names::TeamColor | sentez_types::names::Neutral
        )
        .then(|| self.team_snapshot(id));
        let inst = self.instances.get_mut(&id).expect("checked");
        inst.props.insert(name.to_owned(), value);
        if let Some(before) = membership {
            self.notify_teams(before);
        }
        self.push_event(DomEvent::PropertyChanged {
            id,
            name: name.to_owned(),
        });
        self.notify_palette(id, palette);
    }

    /// Commit a single simulation sample. Observers see one journal entry and individual signals.
    pub fn write_motion(
        &mut self,
        id: InstanceId,
        pose: Option<sentez_types::CFrame>,
        linear: Option<sentez_types::Vector3>,
        angular: Option<sentez_types::Vector3>,
    ) {
        use sentez_types::names as n;
        let changes = [
            (n::CFrame, pose.map(Variant::CFrame)),
            (n::AssemblyLinearVelocity, linear.map(Variant::Vector3)),
            (n::AssemblyAngularVelocity, angular.map(Variant::Vector3)),
        ];
        if self.recording.is_some() {
            for (name, value) in changes {
                if let Some(value) = value {
                    let _ = self.set_property(id, name, value);
                }
            }
            return;
        }
        let Some(inst) = self.instances.get_mut(&id) else {
            return;
        };
        if !self.db.is_a(&inst.class, n::BasePart) {
            return;
        }
        let before = self.events.len();
        for (name, value) in changes {
            let Some(value) = value else { continue };
            if let Some(slot) = inst.props.get_mut(name) {
                if *slot == value {
                    continue;
                }
                *slot = value;
            } else {
                inst.props.insert(name.to_owned(), value);
            }
            self.events.push(DomEvent::PropertyChanged {
                id,
                name: name.to_owned(),
            });
        }
        if self.events.len() != before {
            self.record_change(Change::Property(id));
        }
    }
    pub fn attribute(&self, id: InstanceId, name: &str) -> Option<&Variant> {
        self.instances.get(&id)?.attributes.get(name)
    }

    pub fn set_attribute(&mut self, id: InstanceId, name: &str, value: Option<Variant>) {
        let Some(inst) = self.instances.get_mut(&id) else {
            return;
        };
        let old = inst.attributes.get(name).cloned();
        if old == value {
            return;
        }
        if let Some(rec) = &mut self.recording {
            rec.push(Op::Attribute {
                id,
                name: name.into(),
                old,
                new: value.clone(),
            });
        }
        if let Some(v) = value {
            inst.attributes.insert(name.into(), v);
        } else {
            inst.attributes.remove(name);
        }
        self.push_event(DomEvent::AttributeChanged {
            id,
            name: name.into(),
        });
    }
}

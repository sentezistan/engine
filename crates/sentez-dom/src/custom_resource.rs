//! Schema attributes hold defaults. Resource attributes hold only explicit overrides.
use crate::attributes::valid_attribute_name;
use crate::{DataModel, DomError};
use sentez_types::{names as n, InstanceId, Variant};

fn supported(value: &Variant) -> bool {
    match value {
        Variant::Float(x) => x.is_finite(),
        Variant::Vector2(v) => v.x.is_finite() && v.y.is_finite(),
        Variant::Vector3(v) => v.x.is_finite() && v.y.is_finite() && v.z.is_finite(),
        Variant::Color3(c) => c.r.is_finite() && c.g.is_finite() && c.b.is_finite(),
        Variant::Bool(_) | Variant::Int(_) | Variant::String(_) => true,
        _ => false,
    }
}

impl DataModel {
    pub fn resource_schema(&self, id: InstanceId) -> Option<InstanceId> {
        match self.class(id)? {
            n::ResourceSchema => Some(id),
            n::CustomResource => match self.property(id, n::Schema)? {
                Variant::Ref(Some(schema)) if self.is_a(schema, n::ResourceSchema) => Some(schema),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn resource_field(&self, id: InstanceId, name: &str) -> Result<&Variant, DomError> {
        let default = self
            .resource_schema(id)
            .and_then(|schema| self.attribute(schema, name))
            .filter(|v| supported(v))
            .ok_or_else(|| DomError::UnknownMember(name.into(), self.name(id).into()))?;
        // Preserve incompatible overrides for Undo when a schema is changed.
        Ok(self
            .attribute(id, name)
            .filter(|v| supported(v) && v.type_name() == default.type_name())
            .unwrap_or(default))
    }

    pub fn set_resource_field(
        &mut self,
        id: InstanceId,
        name: &str,
        value: Option<Variant>,
    ) -> Result<(), DomError> {
        self.set_resource_fields(name, [(id, value)])
    }

    /// Validate all selected targets before writing any overrides or history entries.
    pub fn set_resource_fields(
        &mut self,
        name: &str,
        mut updates: impl AsMut<[(InstanceId, Option<Variant>)]>,
    ) -> Result<(), DomError> {
        let updates = updates.as_mut();
        for (id, value) in updates.iter_mut() {
            if let Some(Variant::Int(i)) = value {
                *value = Some(Variant::Float(*i as f64));
            }
            self.validate_resource_field(*id, name, value.as_ref())?;
        }
        for (id, value) in updates {
            self.set_attribute(*id, name, value.take());
        }
        Ok(())
    }

    fn validate_resource_field(
        &self,
        id: InstanceId,
        name: &str,
        value: Option<&Variant>,
    ) -> Result<(), DomError> {
        if !valid_attribute_name(name) {
            return Err(DomError::UnknownMember(name.into(), self.name(id).into()));
        }
        let expected = if self.is_a(id, n::ResourceSchema) {
            self.attribute(id, name)
        } else {
            Some(self.resource_field(id, name)?)
        };
        if let Some(v) = value {
            if !supported(v) || expected.is_some_and(|e| e.type_name() != v.type_name()) {
                return Err(DomError::TypeMismatch {
                    prop: name.into(),
                    expected: expected.map_or(n::ResourceSchema, Variant::type_name).into(),
                    got: v.type_name().into(),
                });
            }
        }
        Ok(())
    }
}

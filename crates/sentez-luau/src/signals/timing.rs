//! Signal delivery policy for the loaded place.

use mlua::{MultiValue, Value};
use sentez_dom::DataModel;
use sentez_types::names as n;
use serde::de::value::{Error, StrDeserializer};
use serde::Deserialize;

#[derive(Clone, Copy, Default, Deserialize)]
pub(super) enum Timing {
    #[default]
    Immediate,
    Deferred,
    AncestryDeferred,
}

impl Timing {
    pub(super) fn for_place(dm: &DataModel) -> Self {
        let item = dm
            .find_service(n::Workspace)
            .and_then(|id| dm.property(id, n::SignalBehavior))
            .and_then(|v| v.as_enum_value())
            .and_then(|value| dm.db().enum_info(n::SignalBehavior)?.by_value(value));
        item.and_then(|item| Self::deserialize(StrDeserializer::<Error>::new(&item.name)).ok())
            .unwrap_or_default()
    }

    pub(super) fn defers(self, name: &str, args: &MultiValue) -> bool {
        match self {
            Self::Immediate => false,
            Self::Deferred => true,
            Self::AncestryDeferred => match name {
                n::AncestryChanged
                | n::ChildAdded
                | n::ChildRemoved
                | n::DescendantAdded
                | n::DescendantRemoving => true,
                n::Changed => {
                    matches!(args.front(), Some(Value::String(key)) if key.as_bytes().as_ref() == n::Parent.as_bytes())
                }
                _ => name.strip_prefix("PropertyChanged:") == Some(n::Parent),
            },
        }
    }
}

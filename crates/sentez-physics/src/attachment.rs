//! `Attachment`: the part and local frame a constraint reference resolves to.

use crate::part_state::ref_prop;
use sentez_dom::DataModel;
use sentez_types::{CFrame, InstanceId};

pub(crate) fn attachment(
    dm: &DataModel,
    id: InstanceId,
    prop: &str,
) -> Option<(InstanceId, CFrame)> {
    let att = ref_prop(dm, id, prop)?;
    let part = dm.parent(att)?;
    if !dm.is_a(part, sentez_types::names::BasePart) {
        return None;
    }
    let cf = dm.property(att, sentez_types::names::CFrame)?.as_cframe()?;
    Some((part, cf))
}

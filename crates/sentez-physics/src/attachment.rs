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
    sentez_dom::attachment::in_part(dm, att)
}

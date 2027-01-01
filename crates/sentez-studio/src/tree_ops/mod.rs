//! Explorer-level edits on the session: insert, clipboard, group, reparent, rename, save selection.
//! Every operation is one undo step.

use crate::config;
use crate::parenting;
use crate::session::{find_container, EditorSession};
use sentez_dom::DataModel;
use sentez_types::glam::Vec3;
use sentez_types::{InstanceId, Variant, Vector3};

mod clipboard;
mod drop_rules;
mod insert;
pub(crate) use insert::create_default;
mod structure;
#[cfg(test)]
mod tests;

use drop_rules::attach;
pub use drop_rules::can_drop;
use drop_rules::check_class;
use drop_rules::check_drop;

type TreeReport = Vec<(InstanceId, Result<InstanceId, String>)>;

use egui::Pos2;
use sentez_types::InstanceId;

/// What a click, key or menu entry in the Explorer asks for. Collected while drawing, applied afterwards.
pub enum TreeAction {
    Cut,
    Copy,
    Paste {
        into: bool,
    },
    Duplicate,
    Delete,
    Group(&'static str),
    /// Model, or Frame when only GUI objects are selected.
    GroupDefault,
    Insert(InstanceId, String),
    ImportModel(InstanceId),
    SelectChildren(InstanceId),
    Focus,
    Export(&'static str),
    Ungroup,
    InsertPopup(InstanceId, Pos2),
    SaveAs,
    StartRename(InstanceId),
    Rename(InstanceId, String),
    Defaults(InstanceId),
    RestoreDefaults(InstanceId),
    BlockCharacter(InstanceId),
    OpenScript(InstanceId),
    AskAssistant(InstanceId),
}

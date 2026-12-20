/// Blend order, lowest first. Higher priorities take their weight before lower ones get any.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    Core,
    Idle,
    Movement,
    Action,
    Action2,
    Action3,
    Action4,
}

impl Priority {
    pub const ALL: &'static [Priority] = &[
        Priority::Core,
        Priority::Idle,
        Priority::Movement,
        Priority::Action,
        Priority::Action2,
        Priority::Action3,
        Priority::Action4,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Priority::Core => "Core",
            Priority::Idle => "Idle",
            Priority::Movement => "Movement",
            Priority::Action => "Action",
            Priority::Action2 => "Action2",
            Priority::Action3 => "Action3",
            Priority::Action4 => "Action4",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|p| p.name() == name)
    }
}

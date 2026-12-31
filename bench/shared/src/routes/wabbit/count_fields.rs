pub const MAX_TYPED: u32 = 20;

/// What is counted. The form posts these values.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Of {
    Moved,
    InLocal,
    OnGrid,
}

/// Whether pilots are counted all together or per alliance or corporation.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Together {
    All,
    Group,
}

pub const OF: [(Of, &str, &str); 3] = [
    (Of::Moved, "moved", "arrive or leave within"),
    (Of::InLocal, "in_local", "are in local at once"),
    (Of::OnGrid, "on_grid", "are on a grid at once"),
];
pub const TOGETHER: [(Together, &str, &str); 2] = [
    (Together::All, "all", "everyone together"),
    (Together::Group, "group", "one alliance or corporation"),
];

/// A count as submitted by the form.
#[derive(Clone, Debug)]
pub struct TypedCount {
    /// The number of pilots. Empty if the rule has no count.
    pub pilots_counted: String,
    pub of: Of,
    /// Only used for `Of::Moved`.
    pub minutes: String,
    pub together: Together,
}

impl Default for TypedCount {
    fn default() -> Self {
        TypedCount {
            pilots_counted: String::new(),
            of: Of::Moved,
            minutes: "2".to_owned(),
            together: Together::All,
        }
    }
}

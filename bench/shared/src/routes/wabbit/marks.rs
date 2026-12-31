/// How strong the interference in a system is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Band {
    Low,
    Medium,
    High,
}

impl Band {
    pub fn text(self) -> &'static str {
        match self {
            Band::Low => "low",
            Band::Medium => "medium",
            Band::High => "high",
        }
    }
}

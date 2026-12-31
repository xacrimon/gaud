//! The filter that rules and history pages share, as the user typed it.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source {
    Map,
    Grid,
    Local,
    Sites,
}

impl Source {
    pub const EVERY: [Source; 4] = [Source::Map, Source::Grid, Source::Local, Source::Sites];

    /// Where the events of the source happen, which is its label in forms with several sources.
    pub fn place(self) -> &'static str {
        match self {
            Source::Map => "on the map",
            Source::Grid => "on a grid",
            Source::Local => "in local",
            Source::Sites => "sites",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    CynoLit,
    CynoFewer,
    CynoGone,
    GeneratorUp,
    GeneratorGone,
    InterferenceRose,
    InterferenceFell,
    InterferenceGone,
    Arrived,
    Left,
    JumpedIn,
    JumpedOut,
    WarpedIn,
    WarpedOff,
    Undocked,
    Docked,
    TookGate,
    Destroyed,
    EnteredSystem,
    LeftSystem,
    SiteAppeared,
    SiteGone,
}

impl Kind {
    pub const EVERY: [Kind; 22] = [
        Kind::CynoLit,
        Kind::CynoFewer,
        Kind::CynoGone,
        Kind::GeneratorUp,
        Kind::GeneratorGone,
        Kind::InterferenceRose,
        Kind::InterferenceFell,
        Kind::InterferenceGone,
        Kind::Arrived,
        Kind::Left,
        Kind::JumpedIn,
        Kind::JumpedOut,
        Kind::WarpedIn,
        Kind::WarpedOff,
        Kind::Undocked,
        Kind::Docked,
        Kind::TookGate,
        Kind::Destroyed,
        Kind::EnteredSystem,
        Kind::LeftSystem,
        Kind::SiteAppeared,
        Kind::SiteGone,
    ];

    /// Returns the value that forms post.
    pub fn value(self) -> &'static str {
        match self {
            Kind::CynoLit => "cyno_lit",
            Kind::CynoFewer => "cyno_fewer",
            Kind::CynoGone => "cyno_gone",
            Kind::GeneratorUp => "generator_up",
            Kind::GeneratorGone => "generator_gone",
            Kind::InterferenceRose => "interference_rose",
            Kind::InterferenceFell => "interference_fell",
            Kind::InterferenceGone => "interference_gone",
            Kind::Arrived => "arrived",
            Kind::Left => "left",
            Kind::JumpedIn => "jumped_in",
            Kind::JumpedOut => "jumped_out",
            Kind::WarpedIn => "warped_in",
            Kind::WarpedOff => "warped_off",
            Kind::Undocked => "undocked",
            Kind::Docked => "docked",
            Kind::TookGate => "took_gate",
            Kind::Destroyed => "destroyed",
            Kind::EnteredSystem => "entered_system",
            Kind::LeftSystem => "left_system",
            Kind::SiteAppeared => "site_appeared",
            Kind::SiteGone => "site_gone",
        }
    }

    /// Returns the name shown to users, like `jumped in`.
    pub fn words(self) -> String {
        self.value().replace('_', " ")
    }

    pub fn source(self) -> Source {
        match self {
            Kind::CynoLit
            | Kind::CynoFewer
            | Kind::CynoGone
            | Kind::GeneratorUp
            | Kind::GeneratorGone
            | Kind::InterferenceRose
            | Kind::InterferenceFell
            | Kind::InterferenceGone => Source::Map,
            Kind::EnteredSystem | Kind::LeftSystem => Source::Local,
            Kind::SiteAppeared | Kind::SiteGone => Source::Sites,
            _ => Source::Grid,
        }
    }
}

/// A filter as sent by a form. Empty fields don't add a condition.
#[derive(Clone, Default, Debug)]
pub struct Typed {
    pub kinds: Vec<Kind>,
    pub at_least: String,
    pub ships: String,
    pub alliances: String,
    pub corporations: String,
    pub pilots: String,
    pub places: String,
    pub exclude: String,
    pub sites: String,
}

/// The error message for each invalid field of a form, by the name of the field.
#[derive(Clone, Default, Debug)]
pub struct Mistakes(pub Vec<(&'static str, String)>);

impl Mistakes {
    pub fn get(&self, field: &str) -> Option<&str> {
        let found = self.0.iter().find(|(name, _)| *name == field);
        found.map(|(_, why)| why.as_str())
    }
}

/// The longest text a field of a filter takes.
pub const MAX_TYPED: u32 = 4000;

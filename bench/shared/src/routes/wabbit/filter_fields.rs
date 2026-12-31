use super::filters::{self, Mistakes, Typed};
use super::paging::{self, Scrolled};

/// The query of a history page, which has a filter, a period and a page.
#[derive(Clone, Default, Debug)]
pub struct Asked {
    pub scrolled: Scrolled,
    pub typed: Typed,
    /// The error message for each invalid field of `typed`.
    pub mistakes: Mistakes,
}

impl Asked {
    /// Returns the URL of the first page with the same filter and period at `path`, with the
    /// fields in `other` replaced.
    pub fn link(&self, path: &str, other: &[(&str, &str)]) -> String {
        let typed = &self.typed;
        let period = &self.scrolled.period;
        let mut fields = vec![
            ("at_least", typed.at_least.as_str()),
            ("ships", &typed.ships),
            ("alliances", &typed.alliances),
            ("corporations", &typed.corporations),
            ("pilots", &typed.pilots),
            ("places", &typed.places),
            ("exclude", &typed.exclude),
            ("sites", &typed.sites),
            ("from", &period.since),
            ("until", &period.until),
        ];
        for kind in typed.kinds.iter().rev() {
            fields.insert(0, ("kinds", kind.value()));
        }
        for (name, value) in other {
            match fields.iter_mut().find(|(field, _)| field == name) {
                Some(field) => field.1 = value,
                None => fields.push((name, value)),
            }
        }
        paging::link(path, &fields)
    }

    pub fn is_everything(&self) -> bool {
        self.link("", &[]).is_empty()
    }
}

/// Makes up a filter with a few fields filled in, for the pages that show one.
pub fn example(kinds: &[filters::Kind]) -> Typed {
    Typed {
        kinds: kinds.to_vec(),
        alliances: "Cobalt Federation, Jade <Pact>".to_owned(),
        places: "Ashen Reach, Belcor 5 jumps".to_owned(),
        ..Typed::default()
    }
}

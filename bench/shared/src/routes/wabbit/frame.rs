use super::addresses;

pub const PAGES: [(&str, &str); 8] = [
    ("live map", addresses::MAP),
    ("history", addresses::HISTORY),
    ("alerts", addresses::ALERTS),
    ("rulesets", addresses::RULESETS),
    ("grids", addresses::GRIDS),
    ("local", addresses::LOCAL),
    ("sites", addresses::SITES),
    ("skynet clients", addresses::CLIENTS),
];
pub const ADMIN_PAGES: [(&str, &str); 2] =
    [("proxies", addresses::PROXIES), ("users", addresses::USERS)];

/// What the frame of a page needs to know about the request.
pub struct Frame {
    pub title: String,
    /// The path of the request.
    pub path: String,
    /// An entry for each ruleset the viewer subscribes to, which is true if they want sound.
    pub subscriptions: Vec<bool>,
    /// Leaves out the page column.
    pub full_width: bool,
}

impl Frame {
    pub fn new(title: impl Into<String>, path: impl Into<String>) -> Self {
        Frame {
            title: title.into(),
            path: path.into(),
            subscriptions: vec![false, true, false],
            full_width: false,
        }
    }
}

/// Returns the pages in the bar, which has more of them for an admin.
pub fn pages(admin: bool) -> impl Iterator<Item = &'static (&'static str, &'static str)> + Clone {
    PAGES
        .iter()
        .chain(ADMIN_PAGES.iter().filter(move |_| admin))
}

/// Returns the `aria-current` of the link to `href` on the page at `path`.
///
/// The link is also marked as current on subpages.
pub fn marked(path: &str, href: &str) -> Option<&'static str> {
    if path == href {
        return Some("page");
    }
    let rest = path.strip_prefix(href)?;
    rest.starts_with('/').then_some("true")
}
